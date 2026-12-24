use crate::helpers::*;
use crate::ids::SPLINTERING_WIND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Splintering Wind: {2}{G}: This enchantment deals 1 damage to target creature. Create a 1/1 green Splinter creature token. It has flying and "Cumulative upkeep {G}." When it leaves the battlefield, it deals 1 damage to you and each creature you control. (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPLINTERING_WIND,"Splintering Wind","{2}{G}{G}")
.with_ability(
// No Scryfall token set prints this Splinter.
Ability::activated(vec![mana("{2}{G}")], vec![TargetSpec::creature()], Effect::seq(vec![Effect::damage(1, 0), Effect::create_tokens(CardDefinition::creature_token("Splinter", &[Color::Green], &["Splinter"], 1, 1).with_keywords(&[Keyword::Flying]).with_ability(Ability::cumulative_upkeep("{G}")).with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::damage(1, DamageTo::Several(vec![DamageTo::Players(PlayerRef::Controller), DamageTo::Each(creatures_you_control())]))).with_text("When this token leaves the battlefield, it deals 1 damage to you and each creature you control.")), 1)])).with_text("{2}{G}: This enchantment deals 1 damage to target creature. Create a 1/1 green Splinter creature token. It has flying and \"Cumulative upkeep {G}.\" When it leaves the battlefield, it deals 1 damage to you and each creature you control."))
}
