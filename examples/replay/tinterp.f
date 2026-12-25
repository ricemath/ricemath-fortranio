C     Table interpolation of an old program: linear between table points,
C     linear extrapolation outside. COMMON /TSTAT/ holds a call counter and
C     a scale factor. ILAST is a SAVE variable: the segment of the last point.
      SUBROUTINE TINTERP(N, XT, YT, M, X, Y, ISEG)
      INTEGER N, M, ISEG(0:M-1)
      DOUBLE PRECISION XT(N), YT(N), X(0:M-1), Y(0:M-1)
      INTEGER NCALL, I, K, ILAST
      DOUBLE PRECISION SCALE
      COMMON /TSTAT/ SCALE, NCALL
      SAVE ILAST
      DATA ILAST /1/
      NCALL = NCALL + 1
      DO 20 K = 0, M-1
         I = ILAST
         IF (X(K) .LT. XT(I)) I = 1
   10    IF (I .LT. N-1 .AND. X(K) .GT. XT(I+1)) THEN
            I = I + 1
            GO TO 10
         END IF
         ILAST = I
         ISEG(K) = I
         Y(K) = SCALE*(YT(I) + (YT(I+1)-YT(I))*(X(K)-XT(I))
     &          /(XT(I+1)-XT(I)))
   20 CONTINUE
      RETURN
      END
