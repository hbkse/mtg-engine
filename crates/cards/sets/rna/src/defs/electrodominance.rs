use crate::ids::ELECTRODOMINANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Electrodominance: Electrodominance deals X damage to any target. You may cast a spell with mana value X or less from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELECTRODOMINANCE, "Electrodominance", "{X}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            // The spell's mana value is judged as it's cast (601.3, 716.3),
            // not the card's.
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: Some(Amount::X),
                spells: None,
            },
        ]),
    )
}
