use crate::helpers::*;
use crate::ids::INSATIABLE_FRUGIVORE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Insatiable Frugivore: When this creature enters, create a Food token, then you may exile three cards from your graveyard. If you do, repeat this process.
// {3}{B}, Sacrifice X Foods: Creatures you control get +X/+0 and gain menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSATIABLE_FRUGIVORE,
        "Insatiable Frugivore",
        "{3}{B}",
        &["Rat", "Berserker"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::Process(Box::new(Effect::seq(vec![
            create_food(),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: cost(""),
                    count: 3,
                },
                then: Some(Box::new(Effect::RepeatProcess)),
                otherwise: None,
            },
        ]))))
        .with_text("When this creature enters, create a Food token, then you may exile three cards from your graveyard. If you do, repeat this process."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}"),
                Cost::SacrificeX(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            vec![],
            Effect::seq(vec![
                pump_all(creatures_you_control(), Amount::X),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Menace,
                ),
            ]),
        )
        .with_text("{3}{B}, Sacrifice X Foods: Creatures you control get +X/+0 and gain menace until end of turn."),
    )
}
