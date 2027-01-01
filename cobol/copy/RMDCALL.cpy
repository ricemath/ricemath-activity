      *> Plain derivative and sizing calls. COPY in PROCEDURE DIVISION.
      *> Use RMSTRUCT and RMDETAIL in WORKING-STORAGE; scalar real
      *> values and tables are COMP-2, lengths BINARY-DOUBLE UNSIGNED,
      *> RC BINARY-LONG and NAME-PTR POINTER. See README for lengths.
       RM-CALL-NRTL-LN-GAMMA-DN.
           CALL "rm_activity_nrtl_ln_gamma_dn"
           USING
           BY REFERENCE RM-NRTL
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-REGULAR-FLORY-HUGGINS-LN-GAMMA-DN.
           CALL "rm_activity_regular_flory_huggins_ln_gamma_dn"
           USING
           BY REFERENCE RM-REGULAR
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-REGULAR-LN-GAMMA-DN.
           CALL "rm_activity_regular_ln_gamma_dn"
           USING
           BY REFERENCE RM-REGULAR
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-DN-WORK-LEN.
           CALL "rm_activity_unifac_dn_work_len"
           USING
           BY VALUE G
           BY REFERENCE WORK-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-DORTMUND-EXCESS-ENTHALPY.
           CALL "rm_activity_unifac_dortmund_excess_enthalpy"
           USING
           BY REFERENCE RM-UNIFAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-DORTMUND-LN-GAMMA-DN.
           CALL "rm_activity_unifac_dortmund_ln_gamma_dn"
           USING
           BY REFERENCE RM-UNIFAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-DORTMUND-LN-GAMMA-DT.
           CALL "rm_activity_unifac_dortmund_ln_gamma_dt"
           USING
           BY REFERENCE RM-UNIFAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-DT-WORK-LEN.
           CALL "rm_activity_unifac_dt_work_len"
           USING
           BY VALUE G
           BY REFERENCE WORK-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-EXCESS-ENTHALPY.
           CALL "rm_activity_unifac_excess_enthalpy"
           USING
           BY REFERENCE RM-UNIFAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-LN-GAMMA-DN.
           CALL "rm_activity_unifac_ln_gamma_dn"
           USING
           BY REFERENCE RM-UNIFAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIFAC-LN-GAMMA-DT.
           CALL "rm_activity_unifac_ln_gamma_dt"
           USING
           BY REFERENCE RM-UNIFAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-UNIQUAC-LN-GAMMA-DN.
           CALL "rm_activity_uniquac_ln_gamma_dn"
           USING
           BY REFERENCE RM-UNIQUAC
           BY VALUE T
           BY REFERENCE X(1)
           BY VALUE X-LEN
           BY REFERENCE WORK(1)
           BY VALUE WORK-LEN
           BY REFERENCE OUT(1)
           BY VALUE OUT-LEN
           BY REFERENCE RM-DETAIL
           RETURNING RC.
       RM-CALL-VERSION.
           CALL "rm_activity_version"
           RETURNING NAME-PTR.
