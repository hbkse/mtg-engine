use crate::ids::REWRITE_REGRETS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rewrite Regrets: Return target creature or planeswalker card with mana value 6 or less from your graveyard to the battlefield. Empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REWRITE_REGRETS, "Rewrite Regrets", "{3}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .any_type(&[CardType::Creature, CardType::Planeswalker])
                .max_mana_value(6)
                .you_control(),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::empower_jace(2),
        ]),
    )
}
