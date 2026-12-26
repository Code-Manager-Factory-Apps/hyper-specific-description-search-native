import { describe, expect, it } from 'vitest';
import { localSearch, type AppState } from '../src/api';

const state: AppState = { items: [
  { id: 'one', title: 'Palm Springs', source: 'Demo films', content: 'Two wedding guests become trapped in a repeating day in the desert and slowly change how they face it.' },
  { id: 'two', title: 'Letters from the Roof', source: 'Demo notes', content: 'A note about deadlines: name the next smallest action, set a time, and tell the team early when a date slips.' },
], history: [] };

describe('local search', () => {
  it('ranks the remembered repeating day movie first with match evidence', () => {
    const result = localSearch(state, "movie where the day repeats but it isn't Groundhog Day");
    expect(result.results[0].item.title).toBe('Palm Springs');
    expect(result.results[0].evidence.length).toBeGreaterThan(0);
    expect(result.results[0].confidence).toBeTruthy();
  });
  it('asks a follow-up when the query is broad and refines from an answer', () => {
    expect(localSearch(state, 'movie').questions.length).toBeGreaterThan(0);
    expect(localSearch(state, 'movie', 'repeating day desert wedding').results[0].item.title).toBe('Palm Springs');
  });
  it('reports no good match for unrelated memories', () => {
    const result = localSearch(state, 'quantum submarines in saffron orbit');
    expect(result.no_good_match).toBe(true);
    expect(result.results).toHaveLength(0);
  });
});
