use crate::helpers::*;
use crate::ids::VIVIEN_REID;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vivien Reid: +1: Look at the top four cards of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. −3: Destroy target artifact, enchantment, or creature with flying. −8: You get an emblem with "Creatures you control get +2/+2 and have vigilance, trample, and indestructible."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(VIVIEN_REID, "Vivien Reid", "{3}{G}{G}", "Vivien", 5)
        .legendary()
        .with_ability(Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().any_type(&[Creature, Land]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ).with_text("+1: Look at the top four cards of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."))
        .with_ability(Ability::loyalty(
            -3,
            vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(Artifact),
                ObjectFilter::permanent().with_type(Enchantment),
                ObjectFilter::creature().with_keyword(Flying),
            ]))],
            Effect::Destroy(Objects::Target(0)),
        ).with_text("−3: Destroy target artifact, enchantment, or creature with flying."))
        .with_ability(Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                abilities: vec![
                    Ability::anthem(creatures_you_control(), 2, 2),
                    Ability::grant(creatures_you_control(), Vigilance),
                    Ability::grant(creatures_you_control(), Trample),
                    Ability::grant(creatures_you_control(), Indestructible),
                ],
            },
        ).with_text("−8: You get an emblem with \"Creatures you control get +2/+2 and have vigilance, trample, and indestructible.\""))
}
