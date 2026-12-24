use crate::ids::KITSUNE_ACE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kitsune Ace: Whenever a Vehicle you control attacks, choose one —
// • That Vehicle gains first strike until end of turn.
// • Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITSUNE_ACE, "Kitsune Ace", "{1}{W}", &["Fox", "Pilot"], 2, 2)
        .with_ability(
            Ability::triggered_modal(
                Trigger::attacks(ObjectFilter::permanent().subtype("Vehicle").you_control()),
                None,
                vec![
                    (
                        vec![],
                        Effect::gain_keyword(Objects::Triggering, Keyword::FirstStrike),
                    ),
                    (vec![], Effect::Untap(Objects::This)),
                ],
                false,
            )
            .with_text("Whenever a Vehicle you control attacks, choose one —\n• That Vehicle gains first strike until end of turn.\n• Untap this creature."),
        )
}
