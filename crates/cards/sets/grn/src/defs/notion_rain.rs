use crate::ids::NOTION_RAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Notion Rain: Surveil 2, then draw two cards. Notion Rain deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOTION_RAIN, "Notion Rain", "{1}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::surveil(2),
            Effect::draw(2),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
