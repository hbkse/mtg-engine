use crate::helpers::*;
use crate::ids::DEVOURING_SUGARMAW_HAVE_FOR_DINNER;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Menace, Trample},
    Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Devouring Sugarmaw: Menace, trample
// At the beginning of your upkeep, you may sacrifice an artifact, enchantment, or token. If you don't, tap this creature.
// // Have for Dinner: Create a 1/1 white Human creature token and a Food token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOURING_SUGARMAW_HAVE_FOR_DINNER,
        "Devouring Sugarmaw",
        "{2}{B}{B}",
        &["Horror"],
        6,
        6,
    )
    .with_keywords(&[Menace, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .any_of(vec![
                            ObjectFilter::permanent().with_type(CardType::Artifact),
                            ObjectFilter::permanent().with_type(CardType::Enchantment),
                            ObjectFilter::permanent().token(true),
                        ])
                        .you_control(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Tap(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, you may sacrifice an artifact, enchantment, or token. If you don't, tap this creature."),
    )
    .with_adventure(
        CardDefinition::instant(
            DEVOURING_SUGARMAW_HAVE_FOR_DINNER,
            "Have for Dinner",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::create_together(vec![
                Effect::create_tokens(token("woe", token_ids::HUMAN_1_1_WHITE), 1),
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            ]),
        ),
    )
}
