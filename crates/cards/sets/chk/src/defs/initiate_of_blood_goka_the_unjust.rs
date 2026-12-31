use crate::ids::INITIATE_OF_BLOOD_GOKA_THE_UNJUST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Initiate of Blood: {T}: This creature deals 1 damage to target creature that was dealt damage this turn. When that creature dies this turn, flip this creature.
// // Goka the Unjust: {T}: Goka deals 4 damage to target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INITIATE_OF_BLOOD_GOKA_THE_UNJUST, "Initiate of Blood", "{3}{R}", &["Ogre", "Shaman"], 2, 2)
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().was_dealt_damage_this_turn())], Effect::seq(vec![
    Effect::damage(1, 0),
    Effect::delayed(DelayedAt::LeavesBattlefield { target: Objects::Target(0), to_graveyard: true, to_exile: false, elsewhere: false }, Effect::Flip(Objects::This)).this_turn(),
])).with_text("{T}: This creature deals 1 damage to target creature that was dealt damage this turn. When that creature dies this turn, flip this creature."))
.flips_into(CardDefinition::creature(INITIATE_OF_BLOOD_GOKA_THE_UNJUST, "Goka the Unjust", "", &["Ogre", "Shaman"], 4, 4)
.legendary()
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().was_dealt_damage_this_turn())], Effect::damage(4, 0)).with_text("{T}: Goka deals 4 damage to target creature that was dealt damage this turn.")))
}
