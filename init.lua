-- geometry-dash-notes-2026 module set (build evhy-b71c19)
local weights = {
  core = 4,,
  utils = 7,,
  misc = 3,}

local M = {}

M.BUILD = "evhy-b71c19"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 3 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- jz7u-5fae
