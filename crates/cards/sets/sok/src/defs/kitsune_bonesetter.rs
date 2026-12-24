use crate::helpers::*;
use crate::ids::KITSUNE_BONESETTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kitsune Bonesetter: {T}: Prevent the next 3 damage that would be dealt to target creature this turn. Activate only if you have more cards in hand than each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITSUNE_BONESETTER, "Kitsune Bonesetter", "{2}{W}", &["Fox", "Cleric"], 0, 1)
.with_ability(Ability::Activated(ActivatedAbility { condition: Some(more_cards_in_hand()), ..ActivatedAbility::new(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(3))) }).with_text("{T}: Prevent the next 3 damage that would be dealt to target creature this turn. Activate only if you have more cards in hand than each opponent."))
}
