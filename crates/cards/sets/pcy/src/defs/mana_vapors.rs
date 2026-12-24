use crate::ids::MANA_VAPORS;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mana Vapors: Lands target player controls don't untap during their next untap step.
pub fn card() -> CardDefinition {
    // Rule 611.2c: a rule of the game for that player through their next
    // untap step, so lands they get later don't untap either.
    CardDefinition::sorcery(MANA_VAPORS, "Mana Vapors", "{1}{U}").spell(
        vec![TargetSpec::player()],
        Effect::ForAsLongAs {
            condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Target(0))),
            effect: Box::new(Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::Restriction {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    restriction: Restriction::DoesntUntap,
                },
            )),
        },
    )
}
