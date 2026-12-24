use crate::helpers::*;
use crate::ids::IMPOSSIBLE_MAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Impossible Man: Flying
// {2}{U}: Impossible Man becomes a copy of another target permanent until end of turn, except his name is Impossible Man.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMPOSSIBLE_MAN, "Impossible Man", "{2}{U}", &["Alien", "Shapeshifter"], 1, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(
    vec![mana("{2}{U}")],
    vec![TargetSpec::permanent().other()],
    // Rules 707.4 / 707.9b.
    Effect::BecomeCopy {
        what: Objects::This,
        of: Objects::Target(0),
        except: CopyExceptions { name: Some("Impossible Man".into()), ..Default::default() },
        keep_this_ability: false,
        until_end_of_turn: true,
    },
).with_text("{2}{U}: Impossible Man becomes a copy of another target permanent until end of turn, except his name is Impossible Man."))
}
