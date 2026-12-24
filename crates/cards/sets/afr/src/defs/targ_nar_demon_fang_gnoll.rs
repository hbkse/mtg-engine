use crate::helpers::*;
use crate::ids::TARG_NAR_DEMON_FANG_GNOLL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Targ Nar, Demon-Fang Gnoll: Pack tactics — Whenever Targ Nar attacks, if you attacked with creatures with total power 6 or greater this combat, attacking creatures get +1/+0 until end of turn.
// {2}{R}{G}: Double Targ Nar's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TARG_NAR_DEMON_FANG_GNOLL,
        "Targ Nar, Demon-Fang Gnoll",
        "{R}{G}",
        &["Gnoll"],
        2,
        2,
    )
    .legendary()
    // Rules 207.2c / 603.4.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Pack tactics — Whenever Targ Nar attacks, if you attacked with creatures with total power 6 or greater this combat, attacking creatures get +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}{G}")],
            vec![],
            Effect::double_power_toughness(Objects::This),
        )
        .with_text("{2}{R}{G}: Double Targ Nar's power and toughness until end of turn."),
    )
}
