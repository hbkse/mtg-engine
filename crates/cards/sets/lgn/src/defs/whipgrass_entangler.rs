use crate::helpers::*;
use crate::ids::WHIPGRASS_ENTANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whipgrass Entangler: {1}{W}: Until end of turn, target creature gains "This creature can't attack or block unless its controller pays {1} for each Cleric on the battlefield."
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIPGRASS_ENTANGLER, "Whipgrass Entangler", "{2}{W}", &["Human", "Cleric"], 1, 3)
    .with_ability(Ability::activated(vec![mana("{1}{W}")], vec![TargetSpec::creature()], Effect::seq(vec![Effect::gain_ability(Objects::Target(0), Ability::Static(StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, cost("{X}")).or_planeswalkers().with_x_is(number_of("Cleric")))), Effect::gain_ability(Objects::Target(0), Ability::Static(StaticAbility::cost_to_block(ObjectFilter::attached_self(), cost("{X}")).with_x_is(number_of("Cleric"))))])).with_text("{1}{W}: Until end of turn, target creature gains \"This creature can't attack or block unless its controller pays {1} for each Cleric on the battlefield.\""))
}
