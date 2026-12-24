use crate::helpers::*;
use crate::ids::NICK_VALENTINE_PRIVATE_EYE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Nick Valentine, Private Eye: Nick Valentine can't be blocked except by artifact creatures.
// Whenever Nick Valentine or another artifact creature you control dies, you may investigate. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(NICK_VALENTINE_PRIVATE_EYE, "Nick Valentine, Private Eye", "{2}{U}", &["Synth", "Detective"], 2, 2)
        .also_type(CardType::Artifact)
        .legendary()
        // Rule 509.1b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().not_type(CardType::Artifact),
            ),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                ])),
                vec![],
                may(Effect::investigate()),
            )
            .with_text("Whenever Nick Valentine or another artifact creature you control dies, you may investigate."),
        )
}
