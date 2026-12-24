use crate::helpers::*;
use crate::ids::EIGANJO_CASTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Eiganjo Castle: {T}: Add {W}.
// {W}, {T}: Prevent the next 2 damage that would be dealt to target legendary creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(EIGANJO_CASTLE, "Eiganjo Castle")
.legendary()
.with_ability(Ability::tap_for_mana(White))
.with_ability(Ability::activated(vec![mana("{W}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().supertype(Supertype::Legendary))], Effect::prevent_next_damage_to_target(0, Amount::Fixed(2))).with_text("{W}, {T}: Prevent the next 2 damage that would be dealt to target legendary creature this turn."))
}
