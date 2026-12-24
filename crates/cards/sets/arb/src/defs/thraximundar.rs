use crate::helpers::*;
use crate::ids::THRAXIMUNDAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Thraximundar: Haste
// Whenever Thraximundar attacks, defending player sacrifices a creature of their choice.
// Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRAXIMUNDAR, "Thraximundar", "{4}{U}{B}{R}", &["Zombie", "Assassin"], 6, 6)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::when_attacks(Effect::PlayerSacrifices {
                player: PlayerRef::DefendingPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            })
            .with_text("Whenever Thraximundar attacks, defending player sacrifices a creature of their choice."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::creature()),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1)),
                },
            )
            .with_text("Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar."),
        )
}
