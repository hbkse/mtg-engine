use crate::ids::ASCEND_FROM_AVERNUS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ascend from Avernus: Return all creature and planeswalker cards with mana value X or less from your graveyard to the battlefield. Exile Ascend from Avernus.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ASCEND_FROM_AVERNUS, "Ascend from Avernus", "{X}{W}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .max_mana_value_amount(Amount::X),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::exile(Objects::This),
        ]),
    )
}
