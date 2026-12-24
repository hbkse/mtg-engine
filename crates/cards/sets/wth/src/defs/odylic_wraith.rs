use crate::helpers::*;
use crate::ids::ODYLIC_WRAITH;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Odylic Wraith: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// Whenever this creature deals damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ODYLIC_WRAITH, "Odylic Wraith", "{3}{B}", &["Wraith"], 2, 2)
        .with_keywords(&[Keyword::Swampwalk])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                discard_for(1, PlayerRef::Triggering),
            )
            .with_text(
                "Whenever this creature deals damage to a player, that player discards a card.",
            ),
        )
}
