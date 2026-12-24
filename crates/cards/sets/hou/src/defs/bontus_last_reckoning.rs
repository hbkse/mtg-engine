use crate::ids::BONTUS_LAST_RECKONING;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Bontu's Last Reckoning: Destroy all creatures. Lands you control don't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BONTUS_LAST_RECKONING, "Bontu's Last Reckoning", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
            // Rule 611.2c: a rule change, so it covers lands that arrive later.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Controller)),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Restriction {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        restriction: Restriction::DoesntUntap,
                    },
                )),
            },
        ]),
    )
}
