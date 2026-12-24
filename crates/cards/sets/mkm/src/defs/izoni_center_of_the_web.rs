use crate::helpers::*;
use crate::ids::IZONI_CENTER_OF_THE_WEB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Izoni, Center of the Web: Menace
// Whenever Izoni enters or attacks, you may collect evidence 4. If you do, create two 2/1 black and green Spider creature tokens with reach and menace. (To collect evidence 4, exile cards with total mana value 4 or greater from your graveyard.)
// Sacrifice four tokens: Surveil 2, then draw two cards. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IZONI_CENTER_OF_THE_WEB,
        "Izoni, Center of the Web",
        "{4}{B}{G}",
        &["Elf", "Detective"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::collect_evidence(4),
                then: Some(Box::new(Effect::create_tokens(
                    token("mkm", token_ids::SPIDER_2_1_BLACK_GREEN),
                    2,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever Izoni enters or attacks, you may collect evidence 4. If you do, create two 2/1 black and green Spider creature tokens with reach and menace."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::sacrifice_permanents(
                ObjectFilter::permanent().token(true).you_control(),
                4,
                vec![],
            )],
            vec![],
            Effect::seq(vec![
                Effect::surveil(2),
                Effect::draw(2),
                Effect::gain_life(2),
            ]),
        )
        .with_text("Sacrifice four tokens: Surveil 2, then draw two cards. You gain 2 life."),
    )
}
