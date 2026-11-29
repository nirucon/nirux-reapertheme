local NIRUVU = "JS:NIRUX/niruvu.jsfx"

function niruvu_installed()
  local p = reaper.GetResourcePath() .. "/Effects/NIRUX/niruvu.jsfx"
  local f = io.open(p, "r")
  if f then f:close() return true end
  reaper.ShowMessageBox("NIRUVU is not installed in " .. p ..
    "\n\nRun: nirux-reapertheme install", "NIRUVU", 0)
  return false
end

-- The index of the first NIRUVU on a track, or -1.
function niruvu_find(tr)
  for fx = 0, reaper.TrackFX_GetCount(tr) - 1 do
    local _, name = reaper.TrackFX_GetFXName(tr, fx, "")
    if name:find("NIRUVU", 1, true) or name:find("niruvu.jsfx", 1, true) then return fx end
  end
  return -1
end

function niruvu_remove(tr)
  local fx = niruvu_find(tr)
  while fx >= 0 do
    reaper.TrackFX_Delete(tr, fx)
    fx = niruvu_find(tr)
  end
end

-- Show the FX of index fx embedded in the mixer strip (and keep the track
-- panel as it was). REAPER keeps this in the FX chain as "WAK a b", where
-- b is 1 for the track panel and 2 for the mixer.
function niruvu_embed(tr, fx, flags)
  local ok, chunk = reaper.GetTrackStateChunk(tr, "", false)
  if not ok then return false end
  local guid = reaper.TrackFX_GetFXGUID(tr, fx)
  if not guid then return false end
  local out, seen, done = {}, false, false
  for line in (chunk .. "\n"):gmatch("([^\n]*)\n") do
    if not done and line:find("FXID " .. guid, 1, true) then
      seen = true
    elseif seen and not done and line:match("^%s*WAK ") then
      local a, b = line:match("WAK (%d+) (%d+)")
      local indent = line:match("^(%s*)")
      b = math.floor(tonumber(b) or 0)
      line = indent .. "WAK " .. (a or "0") .. " " .. (b | flags)
      done = true
    end
    out[#out + 1] = line
  end
  if not done then return false end
  return reaper.SetTrackStateChunk(tr, table.concat(out, "\n"), false)
end

-- Add NIRUVU last in the chain, name it NIRUVU in the FX list and show it
-- in the mixer strip.
function niruvu_add(tr)
  local fx = reaper.TrackFX_AddByName(tr, NIRUVU, false, -1)
  if fx < 0 then return false end
  reaper.TrackFX_SetNamedConfigParm(tr, fx, "renamed_name", "NIRUVU")
  niruvu_embed(tr, fx, 2)
  return true
end
