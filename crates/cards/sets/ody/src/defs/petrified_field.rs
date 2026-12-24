use crate::ids::PETRIFIED_FIELD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Petrified Field: {T}: Add {C}.
// {T}, Sacrifice this land: Return target land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(PETRIFIED_FIELD, "Petrified Field")
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().with_type(CardType::Land))], Effect::ReturnToHand(Objects::Target(0))).with_text("{T}, Sacrifice this land: Return target land card from your graveyard to your hand."))
}
