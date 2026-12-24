use crate::helpers::*;
use crate::ids::PHENOMENON_INVESTIGATORS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Phenomenon Investigators: As this creature enters, choose Believe or Doubt.
// • Believe — Whenever a nontoken creature you control dies, create a 2/2 black Horror enchantment creature token.
// • Doubt — At the beginning of your end step, you may return a nonland permanent you own to your hand. If you do, draw a card.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as [anchor word]
// was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    let as_long_as_chosen = |word, ability| {
        Ability::as_long_as(
            Condition::AnchorWordChosen(word),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    };
    CardDefinition::creature(
        PHENOMENON_INVESTIGATORS,
        "Phenomenon Investigators",
        "{2}{U}{B}",
        &["Human", "Detective"],
        3,
        4,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
    .with_ability(as_long_as_chosen(
        0,
        Ability::triggered(
            Trigger::dies(creatures_you_control().token(false)),
            vec![],
            Effect::create_tokens(token("dsc", token_ids::HORROR_2_2_BLACK_ENCHANTMENT), 1),
        )
        .with_text("Whenever a nontoken creature you control dies, create a 2/2 black Horror enchantment creature token."),
    ))
    .with_ability(as_long_as_chosen(
        1,
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::return_to_hand(nonland_permanent().you_own()),
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may return a nonland permanent you own to your hand. If you do, draw a card."),
    ))
}
