use crate::helpers::*;
use crate::ids::RIDE_THE_AVALANCHE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Ride the Avalanche: The next spell you cast this turn can be cast as though it had flash. When you next cast a spell this turn, put X +1/+1 counters on up to one target creature, where X is the mana value of that spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIDE_THE_AVALANCHE, "Ride the Avalanche", "{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 611.2f / 601.3: a one-use casting permission.
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::Static(StaticAbility::CastAsThoughFlash {
                    spells: ObjectFilter::spell(),
                })),
            },
            // Rules 603.7b / 603.3d: its target is chosen as it triggers.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(ObjectFilter::spell()),
                effect: Box::new(Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: that_spells_mana_value(),
                }),
                targets: vec![TargetSpec::creature().optional()],
                this_turn: true,
            },
        ]),
    )
}
