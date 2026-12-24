use crate::ids::YAROKS_WAVECRASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Yarok's Wavecrasher: When this creature enters, return another creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAROKS_WAVECRASHER,
        "Yarok's Wavecrasher",
        "{3}{U}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(
        // Not targeted: the creature is chosen as the ability resolves
        // (rule 115.10); with none, nothing happens.
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature().you_control().other(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text(
            "When this creature enters, return another creature you control to its owner's hand.",
        ),
    )
}
