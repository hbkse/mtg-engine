use crate::helpers::*;
use crate::ids::MYOJIN_OF_LIFES_WEB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Myojin of Life's Web: Myojin of Life's Web enters with a divinity counter on it if you cast it from your hand.
// Myojin of Life's Web has indestructible as long as it has a divinity counter on it.
// Remove a divinity counter from Myojin of Life's Web: Put any number of creature cards from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYOJIN_OF_LIFES_WEB, "Myojin of Life's Web", "{6}{G}{G}{G}", &["Spirit"], 8, 8)
.legendary()
.with_ability(divinity_counter())
.with_ability(divinity_indestructible())
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: named("divinity"), count: 1 }], vec![], Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![],
        }).with_text("Remove a divinity counter from Myojin of Life's Web: Put any number of creature cards from your hand onto the battlefield."))
}
