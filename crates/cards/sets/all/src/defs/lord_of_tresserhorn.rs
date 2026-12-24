use crate::helpers::*;
use crate::ids::LORD_OF_TRESSERHORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lord of Tresserhorn: When Lord of Tresserhorn enters, you lose 2 life, you sacrifice two creatures, and target opponent draws two cards.
// {B}: Regenerate Lord of Tresserhorn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LORD_OF_TRESSERHORN,"Lord of Tresserhorn","{1}{U}{B}{R}",&["Zombie"],10,4).legendary()
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::opponent()], Effect::seq(vec![lose(2, PlayerRef::Controller), Effect::PlayerSacrifices { player: PlayerRef::Controller, filter: ObjectFilter::creature(), count: Amount::Fixed(2) }, Effect::DrawCards { player: PlayerRef::Target(0), count: Amount::Fixed(2) }])).with_text("When Lord of Tresserhorn enters, you lose 2 life, you sacrifice two creatures, and target opponent draws two cards."))
.with_ability(Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This)).with_text("{B}: Regenerate Lord of Tresserhorn."))
}
