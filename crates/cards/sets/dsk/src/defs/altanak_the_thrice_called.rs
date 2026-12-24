use crate::helpers::*;
use crate::ids::ALTANAK_THE_THRICE_CALLED;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Altanak, the Thrice-Called: Trample
// Whenever Altanak becomes the target of a spell or ability an opponent controls, draw a card.
// {1}{G}, Discard this card: Return target land card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALTANAK_THE_THRICE_CALLED,
        "Altanak, the Thrice-Called",
        "{5}{G}{G}",
        &["Insect", "Beast"],
        9,
        9,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Altanak becomes the target of a spell or ability an opponent controls, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        )
        .with_text("{1}{G}, Discard this card: Return target land card from your graveyard to the battlefield tapped."),
    )
}
