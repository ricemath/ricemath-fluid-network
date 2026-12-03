//! Native bit references for every generated fixture row and protocol helpers.
use ricemath_fluid_network::{Error, Float, Options, work_len};
use ricemath_fluid_network_wasm::{FUNCTION_NAMES, Fault, call, call_with_host};
use std::io::{self, Write};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;
#[rustfmt::skip]
const FILES: [(&str, &str); 12] = [
    ("f64", include_str!("../../tests/fixtures/values.tsv")), ("f32", include_str!("../../tests/fixtures/values_f32.tsv")),
    ("f64", include_str!("../../tests/data/colebrook.tsv")), ("f32", include_str!("../../tests/data/colebrook_f32.tsv")),
    ("f64", include_str!("../../tests/data/friction_explicit.tsv")), ("f32", include_str!("../../tests/data/friction_explicit_f32.tsv")),
    ("f64", include_str!("../../tests/data/pump_inverse.tsv")), ("f32", include_str!("../../tests/data/pump_inverse_f32.tsv")),
    ("f64", include_str!("../../tests/data/tank_curve.tsv")), ("f32", include_str!("../../tests/data/tank_curve_f32.tsv")),
    ("f64", include_str!("../../tests/data/tank_time.tsv")), ("f32", include_str!("../../tests/data/tank_time_f32.tsv")),
];
#[rustfmt::skip]
const INPUTS: [&str; 8] = [include_str!("../../tests/fixtures/net_1.inp"), include_str!("../../tests/fixtures/net_2.inp"),
    include_str!("../../tests/fixtures/bad_node.inp"), include_str!("../../tests/fixtures/bad_number.inp"),
    include_str!("../../tests/fixtures/bad_status.inp"), include_str!("../../tests/fixtures/before_section.inp"),
    include_str!("../../tests/fixtures/few_fields.inp"), include_str!("../../tests/fixtures/bad_units.inp")];
#[rustfmt::skip]
fn at(a: &[f64], i: usize) -> f64 { a.get(i).copied().unwrap_or_default() }
#[rustfmt::skip]
fn size(v: f64) -> Result<usize> { Ok(v.to_string().parse()?) }
#[rustfmt::skip]
fn number(n: usize) -> Result<f64> { Ok(f64::from(u32::try_from(n)?)) }
#[rustfmt::skip]
fn tail(a: &[f64], n: usize) -> &[f64] { a.get(n..).unwrap_or_default() }
#[rustfmt::skip]
fn list(out: &mut Vec<f64>, a: &[f64]) -> Result<()> { out.push(number(a.len())?); out.extend_from_slice(a); Ok(()) }
#[rustfmt::skip]
fn zeros(out: &mut Vec<f64>, n: usize) -> Result<()> { list(out, &vec![0.0; n]) }
#[rustfmt::skip]
fn records(out: &mut Vec<f64>, a: &[f64], pos: &mut usize, n: usize, width: usize) -> Result<()> {
    out.push(number(n)?); out.extend_from_slice(a.get(*pos..*pos+n*width).ok_or("short fixture records")?); *pos += n*width; Ok(())
}
#[rustfmt::skip]
fn slots<T: Float>(name: &str, a: &[f64]) -> Result<Vec<f64>> {
    let mut out = Vec::new();
    match name {
        "gga_solve" | "eps_run" => {
            let nj=size(at(a,2))?; let nr=size(at(a,3))?; let eps=name=="eps_run";
            let nt=if eps {size(at(a,4))?} else {0}; let np=size(at(a,if eps {5} else {4}))?;
            let mut pos=if eps {10} else {5};
            for (n,w) in [(nj,2),(nr,1)] { records(&mut out,a,&mut pos,n,w)?; }
            if eps { records(&mut out,a,&mut pos,nt,5)?; }
            records(&mut out,a,&mut pos,np,7)?;
            let options=Options::<T>::standard();
            if eps { out.extend([0.0,0.0]); list(&mut out,tail(a,pos))?; out.extend([at(a,8),at(a,7),at(a,6)]); }
            else {out.push(0.0);}
            out.extend([options.tolerance.to_f64(),number(options.max_iterations)?]);
            zeros(&mut out,work_len(nj,np))?;
            if eps { out.push(number(nj)?); out.extend(vec![0.0;nj*2]); zeros(&mut out,nr+nt)?; }
            let steps=if eps {size(at(a,6))?} else {1};
            zeros(&mut out,steps*nj)?;
            if eps {zeros(&mut out,steps*np)?; out.extend(vec![0.0;(steps+1)*nt]);}
            else {out.extend(vec![0.0;np]);}
        }
        "inp_counts" | "inp_read" => {
            let text=INPUTS.get(size(at(a,0))?.checked_sub(1).ok_or("input number")?).ok_or("input number")?;
            let bytes:Vec<_>=text.bytes().map(f64::from).collect();
            if name=="inp_counts" {out=bytes;} else {
                list(&mut out,&bytes)?;
                let counts=ricemath_fluid_network::inp_counts(text).map_or([0;4],|c| [c.junctions,c.reservoirs,c.tanks,c.pipes]);
                for n in counts {out.push(number(n)?);}
            }
        }
        "pipe_loss" => { out.extend([at(a,1),at(a,2),0.0,0.0]); out.extend_from_slice(a.get(4..8).ok_or("pipe row")?); out.extend([1.0,at(a,3)]); }
        "hazen_williams_loss" | "darcy_weisbach_loss" | "manning_loss" | "minor_loss" |
        "pump_curve_one_point" | "pump_curve_three_points" | "pump_gain" | "pump_flow_at_head" |
        "emitter_flow" | "pressure_demand" | "colebrook_friction_factor" => out.extend_from_slice(tail(a,1)),
        _ => out.extend_from_slice(a),
    }
    Ok(out)
}
#[rustfmt::skip]
fn loss<T: Float>(args: &[f64], slot: u32, q: f64) -> f64 {
    let mut values=Vec::new();
    let Ok(nj)=size(at(args,0)) else {return f64::NAN}; let mut pos=1+nj*2;
    let Ok(nf)=size(at(args,pos)) else {return f64::NAN}; pos+=1+nf;
    let base=pos+1+usize::try_from(slot/2).unwrap_or_default()*7;
    let pipe=args.get(base..base+7).unwrap_or_default();
    let a=[0.0,0.0,at(pipe,0),at(pipe,1),at(pipe,2),at(pipe,3),at(pipe,4),at(pipe,5),at(pipe,6),q];
    if call::<T>(19,&a,&mut values).is_err() {return f64::NAN;}
    at(&values,usize::try_from(slot%2).unwrap_or_default())
}
#[rustfmt::skip]
fn bits(a: &[f64]) -> String {
    if a.is_empty() {return "-".into();}
    a.iter().map(|v| format!("{:016x}",v.to_bits())).collect::<Vec<_>>().join(",")
}
#[rustfmt::skip]
fn emit<T: Float>(w: &mut impl Write, name: &str, case: usize, a: &[f64], expected: &str) -> Result<()> {
    let function=FUNCTION_NAMES.iter().position(|n| n.to_bytes()==name.as_bytes()).ok_or("unknown fixture function")?;
    let mut out=Vec::new(); let result=call_with_host::<T>(u32::try_from(function)?,a,&mut out,|s,q| loss::<T>(a,s,q));
    let (status,field,error)=match result {
        Ok(()) => (0,"-", "-".to_owned()),
        Err(Fault::BadCall(reason)) => return Err(format!("{name} case {case}: BadCall: {reason}").into()),
        Err(Fault::Core(e)) => { let detail=ricemath_fluid_network_wasm::error_detail(u32::try_from(function)?,&e);
            let (kind,field,error)=match e {
            Error::InvalidInput {name,..} => (1,name,format!("InvalidInput:{name}")),
            Error::Singular {..} => (2,"junction","Singular".into()),
            Error::NoConvergence {..} => (3,"iterations","NoConvergence".into()),
            Error::NoValue {..} => (4,"-","NoValue".into()),
            Error::Parse {line,..} => (5,"line",format!("Parse:{line}")),
            other => return Err(format!("unexpected core error: {other:?}").into()),
            }; let _=kind; (detail.code,field,error)
        },
    };
    let expected=if expected=="code" || expected=="InvalidInput:code" {"InvalidInput:units".into()}
        else if expected!="-" && !expected.contains(':') && !["NoValue","Singular","NoConvergence"].contains(&expected) {format!("InvalidInput:{expected}")} else {expected.to_owned()};
    if error!=expected {return Err(format!("{name} case {case}: {error}, expected {expected}").into());}
    let ty=if T::MANTISSA_DIGITS==53 {"f64"} else {"f32"};
    writeln!(w,"R\t{ty}\t{function}\t{case}\t{}\t{}\t{status}\t{field}",bits(a),bits(&out))?; Ok(())
}
#[rustfmt::skip]
fn replay<T: Float>(w: &mut impl Write, text: &str, count: &mut usize) -> Result<()> {
    for line in text.lines().filter(|l| !l.starts_with('#') && !l.starts_with("function\t") && !l.is_empty()) {
        let mut columns=line.split('\t'); let name=columns.next().ok_or("missing name")?;
        let a=columns.next().ok_or("missing args")?.split(',').map(str::parse).collect::<core::result::Result<Vec<f64>,_>>()?;
        let args=slots::<T>(name,&a)?;
        emit::<T>(w,name,*count,&args,columns.next().ok_or("missing error")?)?; *count+=1;
    }
    Ok(())
}
#[rustfmt::skip]
fn probes<T: Float>(w: &mut impl Write, count: &mut usize) -> Result<()> {
    for (name,args) in [("work_len",vec![1.0,1.0]),("check_slices",vec![0.0,1.0,1.0,0.0,0.0,0.0]),("ldlt_solve",vec![1.0,2.0,4.0])] {
        emit::<T>(w,name,*count,&args,"-")?; *count+=1;
    } Ok(())
}
#[rustfmt::skip]
fn main() -> Result<()> {
    let mut count=0; let mut w=io::BufWriter::new(io::stdout().lock());
    for (ty,text) in FILES {if ty=="f64" {replay::<f64>(&mut w,text,&mut count)?;} else {replay::<f32>(&mut w,text,&mut count)?;}}
    probes::<f64>(&mut w,&mut count)?; probes::<f32>(&mut w,&mut count)?;
    writeln!(w,"END {count}")?; Ok(())
}
