use crate::helpers::mana;
use crate::ids::ASMODEUS_THE_ARCHFIEND;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Asmodeus the Archfiend: Binding Contract — If you would draw a card, exile the top card of your library face down instead.
// {B}{B}{B}: Draw seven cards.
// {B}: Return all cards exiled with Asmodeus to their owner's hand and you lose that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASMODEUS_THE_ARCHFIEND,
        "Asmodeus the Archfiend",
        "{4}{B}{B}",
        &["Devil", "God"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::ExileFaceDownWithSource(
            Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            },
        ))),
    }))
    .with_ability(
        Ability::activated(vec![mana("{B}{B}{B}")], vec![], Effect::draw(7))
            .with_text("{B}{B}{B}: Draw seven cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::ExiledWithThis,
                        what: Aggregate::Count,
                    },
                },
                Effect::ReturnToHand(Objects::ExiledWithThis),
            ]),
        )
        .with_text("{B}: Return all cards exiled with Asmodeus to their owner's hand and you lose that much life."),
    )
}
