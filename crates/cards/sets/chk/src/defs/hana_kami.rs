use crate::helpers::*;
use crate::ids::HANA_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hana Kami: {1}{G}, Sacrifice this creature: Return target Arcane card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HANA_KAMI, "Hana Kami", "{G}", &["Spirit"], 1, 1)
.with_ability(Ability::activated(vec![mana("{1}{G}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().subtype("Arcane").you_own())], Effect::ReturnToHand(Objects::Target(0))).with_text("{1}{G}, Sacrifice this creature: Return target Arcane card from your graveyard to your hand."))
}
