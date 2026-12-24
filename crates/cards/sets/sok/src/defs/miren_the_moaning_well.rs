use crate::helpers::*;
use crate::ids::MIREN_THE_MOANING_WELL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Miren, the Moaning Well: {T}: Add {C}.
// {3}, {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::land(MIREN_THE_MOANING_WELL, "Miren, the Moaning Well")
.legendary()
.with_ability(Ability::tap_for_mana(Colorless))
.with_ability(Ability::activated(vec![
                mana("{3}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ], vec![], Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::PaidForCost,
                what: Quantity::Toughness,
            },
        }).with_text("{3}, {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness."))
}
