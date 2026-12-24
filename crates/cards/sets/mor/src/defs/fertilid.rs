use crate::helpers::*;
use crate::ids::FERTILID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Fertilid: This creature enters with two +1/+1 counters on it.
// {1}{G}, Remove a +1/+1 counter from this creature: Target player searches their library for a basic land card, puts it onto the battlefield tapped, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERTILID, "Fertilid", "{2}{G}", &["Elemental"], 0, 0)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(Ability::activated(
        vec![mana("{1}{G}"), Cost::RemoveCounters { counter: CounterKind::PlusOnePlusOne, count: 1 }],
        vec![TargetSpec::player()],
        Effect::ForEachPlayer {
            players: PlayerRef::Target(0),
            effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::BattlefieldTapped,
            )),
        },
    )
    .with_text("{1}{G}, Remove a +1/+1 counter from this creature: Target player searches their library for a basic land card, puts it onto the battlefield tapped, then shuffles."))
}
