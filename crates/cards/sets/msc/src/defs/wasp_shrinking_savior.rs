use crate::helpers::*;
use crate::ids::WASP_SHRINKING_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wasp, Shrinking Savior: Flying
// Whenever Wasp attacks, up to one other target creature gets -3/-0 until your next turn. Then draw a card for each creature with power less than 0 on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WASP_SHRINKING_SAVIOR, "Wasp, Shrinking Savior", "{2}{U}", &["Human", "Hero"], 1, 3)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::this_attacks(),
    vec![TargetSpec::creature().other().optional()],
    Effect::seq(vec![
        Effect::UntilYourNextTurn(Box::new(Effect::pump(0, -3, 0))),
        Effect::DrawCards { player: PlayerRef::Controller, count: count(ObjectFilter::creature().max_power(-1)) },
    ]),
).with_text("Whenever Wasp attacks, up to one other target creature gets -3/-0 until your next turn. Then draw a card for each creature with power less than 0 on the battlefield."))
}
