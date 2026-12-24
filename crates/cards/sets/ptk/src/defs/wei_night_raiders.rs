use crate::helpers::*;
use crate::ids::WEI_NIGHT_RAIDERS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Wei Night Raiders: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Whenever this creature deals damage to an opponent, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEI_NIGHT_RAIDERS,
        "Wei Night Raiders",
        "{2}{B}{B}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever this creature deals damage to an opponent, that player discards a card.",
        ),
    )
}
