use crate::helpers::*;
use crate::ids::ZHANG_LIAO_HERO_OF_HEFEI;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Zhang Liao, Hero of Hefei: Whenever Zhang Liao deals damage to an opponent, that opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHANG_LIAO_HERO_OF_HEFEI,
        "Zhang Liao, Hero of Hefei",
        "{4}{B}{B}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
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
            "Whenever Zhang Liao deals damage to an opponent, that opponent discards a card.",
        ),
    )
}
