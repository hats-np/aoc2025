(defparameter *list*
  (loop for str in (uiop:read-file-lines "input.txt")
     collect (coerce str 'list)))

(defparameter *current* 50)
(defparameter *count* 0)

(loop for x in *list*
            for n = (parse-integer (coerce (rest x) 'string))
            for func = (case (char-upcase (first x))(#\R #'+)(T   #'-))
            for args = (list *current* n)
            do (setf *current* (apply func args))
               (when (= (mod *current* 100) 0) (incf *count*)))

(print *count*)

(defparameter *pp* 0)
(setf *count* 0)
(setf *current* 50)

(time (loop for x in *list*
            for n = (parse-integer (coerce (rest x) 'string))
            for func = (case (char-upcase (first x))(#\R #'+)(T   #'-))
            do 
	    (loop repeat n
                     do (setf *current* (apply func (list *current* 1)))
                        (when (= (mod *current* 100) 0) (incf *count*) 
			  ))))
         
(print *count*)
