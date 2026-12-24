function test_measured()
    % TEST_MEASURED Check measured inputs against the reference table and the plain calls.
    % Copyright (c) 2026 Kevin J. Rice
    check_reference();
    check_errors();
    check_warning();
    check_plain();
end

function check_reference()
    ns = 'ricemath.fluidnetwork.';
    fid = fopen('tests/data/uncertain_reference.tsv', 'r');
    assert(fid >= 0);
    text = fread(fid, Inf, 'char=>char')';
    fclose(fid);
    lines = strsplit(strtrim(text), char(10));
    warning('off', 'ricemath:fluidnetwork:near_limit');
    checked = 0;
    for row = 1:numel(lines)
        if isempty(lines{row}) || lines{row}(1) == '#'
            continue
        end
        parts = strsplit(lines{row}, char(9));
        x = str2double(strsplit(parts{3}, ','));
        want = str2double(strsplit(parts{4}, ','));
        slot = str2double(parts{2}) + 1;
        spread = 1e-3 * abs(x);
        plain = num2cell(x);
        base = feval([ns, parts{1}], plain{:});
        for mode = 1:3
            use = spread;
            if mode == 2
                use(2:end) = 0;
            elseif mode == 3
                use(:) = 0;
            end
            mixed = cell(size(plain));
            for k = 1:numel(x)
                mixed{k} = struct('value', x(k), 'std_dev', use(k));
            end
            if mode == 2
                mixed{end} = x(end);
            end
            out = feval([ns, parts{1}], mixed{:});
            out = out(slot);
            assert(~isempty(out.value));
            assert(isequal(out.value, base(slot)));
            assert(max(abs(out.gradient - want) ./ max(abs(want), 1e-300)) < 1e-6);
            tol = 1e-9 * out.std_dev + 1e-300;
            assert(abs(out.std_dev - norm(want .* use)) <= tol);
        end
        checked = checked + 1;
    end
    warning('on', 'ricemath:fluidnetwork:near_limit');
    assert(checked > 20);
end

function check_errors()
    ns = 'ricemath.fluidnetwork.';
    good = struct('value', 0.1, 'std_dev', 0.001);
    array = [good, good];
    expect_error(@() feval([ns, 'reynolds'], array, 0.2, 1e-6), 'invalid_input');
    for bad = {-1, Inf, NaN}
        item = struct('value', 0.1, 'std_dev', bad{1});
        try
            feval([ns, 'reynolds'], item, 0.2, 1e-6);
            error('test:none', 'no error');
        catch caught
            assert(~isempty(strfind(caught.message, 'std_dev')));
        end
    end
    [res, err] = feval([ns, 'reynolds'], good, 0, 1e-6);
    assert(isempty(res));
    assert(strcmp(err.kind_name, 'invalid_input'));
end

function check_warning()
    ns = 'ricemath.fluidnetwork.';
    lastwarn('');
    out = feval([ns, 'darcy_friction_factor'], struct('value', 10, 'std_dev', 6), 0.001);
    [~, id] = lastwarn();
    assert(strcmp(id, 'ricemath:fluidnetwork:near_limit'));
    assert(isfinite(out.value));
end

function check_plain()
    ns = 'ricemath.fluidnetwork.';
    value = feval([ns, 'reynolds'], 0.1, 0.2, 1e-6);
    assert(isnumeric(value) && isscalar(value));
    expect_error(@() feval([ns, 'reynolds'], 'a', 0.2, 1e-6), 'invalid_input');
end

function expect_error(handle, kind)
    try
        handle();
    catch caught
        assert(strcmp(caught.identifier, ['ricemath:fluidnetwork:', kind]));
        return
    end
    error('test:none', 'no error');
end

%!test
%! % Given measured inputs, when the wrappers run, then results agree with the reference table.
%! test_measured();
