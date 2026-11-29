-- NIRUX - Remove NIRUVU from all tracks
-- Removes every NIRUVU needle VU meter from the tracks and the master.
-- Installed by nirux-reapertheme. MIT licence.

{COMMON}

reaper.Undo_BeginBlock()
reaper.PreventUIRefresh(1)
for i = 0, reaper.CountTracks(0) - 1 do niruvu_remove(reaper.GetTrack(0, i)) end
niruvu_remove(reaper.GetMasterTrack(0))
reaper.PreventUIRefresh(-1)
reaper.TrackList_AdjustWindows(false)
reaper.Undo_EndBlock("NIRUVU: remove from all tracks", -1)
