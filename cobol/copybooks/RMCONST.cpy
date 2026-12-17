      * Status codes and detail flags of capi/include/ricemath_fluidnetwork.h
      * The low byte of a status is the kind. The upper bits hold the
      * argument position plus one.
       78 RM-FLUIDNETWORK-OK              VALUE 0.
       78 RM-FLUIDNETWORK-INVALID-INPUT   VALUE 1.
       78 RM-FLUIDNETWORK-SINGULAR        VALUE 2.
       78 RM-FLUIDNETWORK-NO-CONVERGENCE  VALUE 3.
       78 RM-FLUIDNETWORK-NO-VALUE        VALUE 4.
       78 RM-FLUIDNETWORK-PARSE           VALUE 5.
       78 RM-FLUIDNETWORK-NULL-POINTER    VALUE 6.
       78 RM-FLUIDNETWORK-PANIC           VALUE 7.
       78 RM-FLUIDNETWORK-UNKNOWN-ERROR   VALUE 8.
       78 RM-FLUIDNETWORK-DETAIL-EXPECTED       VALUE 1.
       78 RM-FLUIDNETWORK-DETAIL-FOUND          VALUE 2.
       78 RM-FLUIDNETWORK-DETAIL-INDEX          VALUE 4.
       78 RM-FLUIDNETWORK-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-FLUIDNETWORK-DETAIL-FOUND-VALUE    VALUE 16.
      * Law codes of rm_fluidnetwork_pipe_loss
       78 RM-LAW-HAZEN-WILLIAMS           VALUE 0.
       78 RM-LAW-DARCY-WEISBACH           VALUE 1.
       78 RM-LAW-MANNING                  VALUE 2.
