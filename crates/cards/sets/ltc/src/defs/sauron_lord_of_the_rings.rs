use crate::helpers::*;
use crate::ids::SAURON_LORD_OF_THE_RINGS;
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

// Sauron, Lord of the Rings: When you cast this spell, amass Orcs 5, mill five cards, then return a creature card from your graveyard to the battlefield.
// Trample
// Whenever a commander an opponent controls dies, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAURON_LORD_OF_THE_RINGS, "Sauron, Lord of the Rings", "{5}{U}{B}{R}", &["Avatar", "Horror"], 9, 9).legendary()
.with_ability(Ability::triggered(Trigger::you_cast_this_spell(), vec![], Effect::seq(vec![
    Effect::amass_you("Orc", 5),
    Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(5) },
    Effect::choose_objects(PlayerRef::Controller, creature_card_in_your_graveyard(), 1).named("chosen"),
    Effect::PutOntoBattlefield { what: Objects::named("chosen"), owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] },
])).with_text("When you cast this spell, amass Orcs 5, mill five cards, then return a creature card from your graveyard to the battlefield."))
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::permanent().commander().opponent_controls()), vec![], Effect::ring_tempts_you()).with_text("Whenever a commander an opponent controls dies, the Ring tempts you."))
}
