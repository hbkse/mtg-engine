use crate::helpers::*;
use crate::ids::DETECTIVES_SATCHEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Detective's Satchel: When this artifact enters, investigate twice. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {T}: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only if you've sacrificed an artifact this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DETECTIVES_SATCHEL, "Detective's Satchel", "{2}{U}{R}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::investigate(),
                Effect::investigate(),
            ]))
            .with_text("When this artifact enters, investigate twice."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::happened_this_turn(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                        ),
                )),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("mkm", token_ids::THOPTER_1_1_COLORLESS), 1),
                )
            })
            .with_text("{T}: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only if you've sacrificed an artifact this turn."),
        )
}
