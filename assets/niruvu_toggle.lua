-- NIRUX - Toggle NIRUVU on selected tracks
-- Puts the NIRUVU needle VU meter last in the FX chain of each selected
-- track and shows it in the mixer strip; on a track that has it, removes
-- it. Installed by nirux-reapertheme. MIT licence.

{COMMON}

local n = reaper.CountSelectedTracks(0)
local master = reaper.GetMasterTrack(0)
local tracks = {}
for i = 0, n - 1 do tracks[#tracks + 1] = reaper.GetSelectedTrack(0, i) end
if reaper.IsTrackSelected(master) then tracks[#tracks + 1] = master end
if #tracks == 0 then
  reaper.ShowMessageBox("Select one or more tracks first.", "NIRUVU", 0)
  return
end
if not niruvu_installed() then return end

reaper.Undo_BeginBlock()
reaper.PreventUIRefresh(1)
local added, removed = 0, 0
for _, tr in ipairs(tracks) do
  if niruvu_find(tr) >= 0 then
    niruvu_remove(tr)
    removed = removed + 1
  elseif niruvu_add(tr) then
    added = added + 1
  end
end
reaper.PreventUIRefresh(-1)
reaper.TrackList_AdjustWindows(false)
reaper.Undo_EndBlock(added > 0 and "NIRUVU: add to selected tracks" or "NIRUVU: remove from selected tracks", -1)
