use crate::helpers::*;
use crate::ids::INFERNAL_DENIZEN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Infernal Denizen: At the beginning of your upkeep, sacrifice two Swamps. If you can't, tap this creature, and an opponent may gain control of a creature you control of their choice for as long as this creature remains on the battlefield.
// {T}: Gain control of target creature for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    let gains_control = |what, player| Effect::ForAsLongAs {
        condition: ForAsLongAs::SourceRemainsOnBattlefield,
        effect: Box::new(Effect::GainControl {
            what,
            player,
            until_end_of_turn: true,
        }),
    };
    CardDefinition::creature(INFERNAL_DENIZEN,"Infernal Denizen","{7}{B}",&["Demon"],5,7)
.with_ability(
// Rule 609.3: with a single Swamp, it's sacrificed and the rest follows.
Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::permanent().subtype("Swamp"), count: Amount::Fixed(2) }.named("sacrificed"), Effect::when(Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::named("sacrificed"), n: 2 })), Effect::seq(vec![Effect::Tap(Objects::This), Effect::ChooseObjects { chooser: PlayerRef::EachOpponent, filter: creatures_you_control(), count: Amount::Fixed(1), add_to_chosen: false, per_type: false, up_to: true, together: vec![] }.named("taken"), gains_control(Objects::named("taken"), PlayerRef::EachOpponent)]))])).with_text("At the beginning of your upkeep, sacrifice two Swamps. If you can't, tap this creature, and an opponent may gain control of a creature you control of their choice for as long as this creature remains on the battlefield."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], gains_control(Objects::Target(0), PlayerRef::Controller)).with_text("{T}: Gain control of target creature for as long as this creature remains on the battlefield."))
}
