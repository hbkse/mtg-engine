use crate::helpers::*;
use crate::ids::DENETHOR_STONE_SEER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Denethor, Stone Seer: When Denethor enters, scry 2.
// {3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DENETHOR_STONE_SEER, "Denethor, Stone Seer", "{1}{U}", &["Human", "Noble"], 1, 3).legendary()
.with_ability(Ability::when_enters(Effect::scry(2)).with_text("When Denethor enters, scry 2."))
.with_ability(Ability::activated(vec![mana("{3}{R}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::player(), TargetSpec::any_target().separate_word()], Effect::seq(vec![
    Effect::become_monarch(PlayerRef::Target(0)),
    Effect::damage(3, DamageTo::Target(1)),
])).with_text("{3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage to any target."))
}
