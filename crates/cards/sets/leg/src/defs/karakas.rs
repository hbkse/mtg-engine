use crate::ids::KARAKAS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karakas: {T}: Add {W}.
// {T}: Return target legendary creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(KARAKAS, "Karakas")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{T}: Return target legendary creature to its owner's hand."),
        )
}
