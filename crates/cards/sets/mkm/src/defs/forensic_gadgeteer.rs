use crate::ids::FORENSIC_GADGETEER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Forensic Gadgeteer: Whenever you cast an artifact spell, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Activated abilities of artifacts you control cost {1} less to activate. This effect can't reduce the mana in that cost to less than one mana.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORENSIC_GADGETEER,
        "Forensic Gadgeteer",
        "{2}{U}",
        &["Vedalken", "Artificer", "Detective"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever you cast an artifact spell, investigate."),
    )
    // Rules 602.2b / 601.2f / 118.7a: never below one mana.
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            Amount::Fixed(1),
        )
        .leaving_at_least(1),
    ))
}
