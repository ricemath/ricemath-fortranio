function s = records_text(records)
%RECORDS_TEXT Join records into text with one newline after each record. Internal.
if iscellstr(records)
    s = sprintf('%s\n', records{:});
elseif ischar(records) && size(records, 1) <= 1
    s = records;
    if ~isempty(s) && s(end) ~= newline, s(end + 1) = newline; end
else
    error('ricemath:fortranio:invalid_input', 'records: must be a character row or a cell array of character rows');
end
end
