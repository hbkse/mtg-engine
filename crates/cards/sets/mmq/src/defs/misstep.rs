use crate::ids::MISSTEP;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Misstep: Creatures target player controls don't untap during that player's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MISSTEP, "Misstep", "{1}{U}").spell(
        vec![TargetSpec::player()],
        // Rule 611.2c: a rule for that player through their next untap step,
        // so creatures that arrive later are covered too (the rulings).
        Effect::ForAsLongAs {
            condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Target(0))),
            effect: Box::new(Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::Restriction {
                    filter: ObjectFilter::creature().you_control(),
                    restriction: Restriction::DoesntUntap,
                },
            )),
        },
    )
}
