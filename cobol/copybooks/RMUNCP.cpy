      * Uncertain calls (-U) of the fluid network C library: one
      * paragraph for each function. PERFORM RM-<NAME>-U after you fill
      * the VALUE and STD-DEV arrays of RM-<NAME>-UD. The paragraph calls
      * rm_fluidnetwork_<name>_propagate with the arrays by reference and
      * leaves the status in RM-U-STATUS. A status 0 can carry a note:
      * read RM-<NAME>-UD-OUT-NOTE after every call.
       RM-REYNOLDS-U.
           IF RM-REYNOLDS-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_reynolds_propagate"
                 USING
                 BY REFERENCE
                    RM-REYNOLDS-UD-VALUE(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-CORR(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_reynolds_propagate"
                 USING
                 BY REFERENCE
                    RM-REYNOLDS-UD-VALUE(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-REYNOLDS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-REYNOLDS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-DARCY-FRICTION-FACTOR-U.
           IF RM-DARCY-FRICTION-FACTOR-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_darcy_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-CORR(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_darcy_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-DARCY-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-COLEBROOK-FRICTION-FACTOR-U.
           IF RM-COLEBROOK-FRICTION-FACTOR-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_colebrook_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-CORR(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_colebrook_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-COLEBROOK-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-CHURCHILL-FRICTION-FACTOR-U.
           IF RM-CHURCHILL-FRICTION-FACTOR-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_churchill_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-CORR(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_churchill_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-CHURCHILL-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-HAALAND-FRICTION-FACTOR-U.
           IF RM-HAALAND-FRICTION-FACTOR-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_haaland_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-CORR(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_haaland_friction_factor_propagate"
                 USING
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAALAND-FRICTION-FACTOR-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-DARCY-WEISBACH-LOSS-U.
           IF RM-DARCY-WEISBACH-LOSS-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_darcy_weisbach_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-CORR(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_darcy_weisbach_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-EMITTER-FLOW-U.
           IF RM-EMITTER-FLOW-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_emitter_flow_propagate"
                 USING
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-VALUE(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-CORR(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_emitter_flow_propagate"
                 USING
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-VALUE(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-EMITTER-FLOW-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-PRESSURE-DEMAND-U.
           IF RM-PRESSURE-DEMAND-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_pressure_demand_propagate"
                 USING
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-VALUE(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-CORR(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_pressure_demand_propagate"
                 USING
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-VALUE(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PRESSURE-DEMAND-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-HAZEN-WILLIAMS-RESISTANCE-U.
           IF RM-HAZEN-WILLIAMS-RESISTANCE-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_hazen_williams_resistance_propagate"
                 USING
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-CORR(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_hazen_williams_resistance_propagate"
                 USING
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-RESISTANCE-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-HAZEN-WILLIAMS-LOSS-U.
           IF RM-HAZEN-WILLIAMS-LOSS-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_hazen_williams_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-CORR(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_hazen_williams_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-MANNING-LOSS-U.
           IF RM-MANNING-LOSS-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_manning_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-CORR(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_manning_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-MANNING-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-MINOR-LOSS-U.
           IF RM-MINOR-LOSS-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_minor_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-CORR(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_minor_loss_propagate"
                 USING
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-VALUE(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-MINOR-LOSS-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-PUMP-CURVE-ONE-POINT-U.
           IF RM-PUMP-CURVE-ONE-POINT-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_pump_curve_one_point_propagate"
                 USING
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-CORR(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_pump_curve_one_point_propagate"
                 USING
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PUMP-CURVE-ONE-POINT-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-BULK-DECAY-U.
           IF RM-BULK-DECAY-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_bulk_decay_propagate"
                 USING
                 BY REFERENCE
                    RM-BULK-DECAY-UD-VALUE(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-CORR(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_bulk_decay_propagate"
                 USING
                 BY REFERENCE
                    RM-BULK-DECAY-UD-VALUE(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-BULK-DECAY-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-BULK-DECAY-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-WALL-RATE-FIRST-ORDER-U.
           IF RM-WALL-RATE-FIRST-ORDER-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_wall_rate_first_order_propagate"
                 USING
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-VALUE(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-CORR(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_wall_rate_first_order_propagate"
                 USING
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-VALUE(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-WALL-RATE-FIRST-ORDER-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-PIPE-TRAVEL-TIME-U.
           IF RM-PIPE-TRAVEL-TIME-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_pipe_travel_time_propagate"
                 USING
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-CORR(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_pipe_travel_time_propagate"
                 USING
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PIPE-TRAVEL-TIME-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-PIPE-STEP-OUTLET-LAG-U.
           IF RM-PIPE-STEP-OUTLET-LAG-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_pipe_step_outlet_lag_propagate"
                 USING
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-CORR(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_pipe_step_outlet_lag_propagate"
                 USING
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PIPE-STEP-OUTLET-LAG-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-TANK-CMIX-STEP-U.
           IF RM-TANK-CMIX-STEP-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_tank_cmix_step_propagate"
                 USING
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-VALUE(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-CORR(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_tank_cmix_step_propagate"
                 USING
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-VALUE(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-TANK-CMIX-STEP-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-HAZEN-WILLIAMS-LOSS-RHW-U.
           IF RM-HAZEN-WILLIAMS-LOSS-RHW-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_hazen_williams_loss_rhw_propagate"
                 USING
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-CORR(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_hazen_williams_loss_rhw_propagate"
                 USING
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-HAZEN-WILLIAMS-LOSS-RHW-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-DARCY-WEISBACH-LOSS-CW-U.
           IF RM-DARCY-WEISBACH-LOSS-CW-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_darcy_weisbach_loss_cw_propagate"
                 USING
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-CORR(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_darcy_weisbach_loss_cw_propagate"
                 USING
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-DARCY-WEISBACH-LOSS-CW-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-PUMP-GAIN-U.
           IF RM-PUMP-GAIN-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_pump_gain_propagate"
                 USING
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-CORR(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_pump_gain_propagate"
                 USING
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PUMP-GAIN-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-PUMP-FLOW-AT-HEAD-U.
           IF RM-PUMP-FLOW-AT-HEAD-UD-USE-CORR
              = 1
              CALL
                 "rm_fluidnetwork_pump_flow_at_head_propagate"
                 USING
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-CORR(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           ELSE
              CALL
                 "rm_fluidnetwork_pump_flow_at_head_propagate"
                 USING
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-STD-DEV(1)
                 BY REFERENCE
                    OMITTED
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-OUT-VALUE(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-OUT-STD-DEV(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-OUT-NOTE(1)
                 BY REFERENCE
                    RM-PUMP-FLOW-AT-HEAD-UD-GRAD(1)
                 BY REFERENCE RM-DETAIL
                 RETURNING RM-U-STATUS
              END-CALL
           END-IF.
       RM-NOTE-TEXT-U.
      * Fills RM-U-TEXT, RM-U-NOTE-KIND and RM-U-NOTE-INPUT from
      * RM-U-NOTE. The input is the position of the named input (1 up),
      * or 0 when the note names none.
           COMPUTE RM-U-NOTE-KIND = FUNCTION MOD(RM-U-NOTE, 256)
           COMPUTE RM-U-NOTE-INPUT = RM-U-NOTE / 256
           CALL "rm_fluid_network_note_text" USING
                BY VALUE RM-U-NOTE
                RETURNING RM-U-TEXT-PTR
           END-CALL
           MOVE SPACES TO RM-U-TEXT
           IF RM-U-TEXT-PTR NOT = NULL
              SET ADDRESS OF RM-U-LINK TO RM-U-TEXT-PTR
              STRING RM-U-LINK DELIMITED BY LOW-VALUE
                  INTO RM-U-TEXT
              END-STRING
           END-IF.
