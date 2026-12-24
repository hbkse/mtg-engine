use crate::helpers::*;
use crate::ids::JARETH_LEONINE_TITAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jareth, Leonine Titan: Whenever Jareth blocks, it gets +7/+7 until end of turn.
// {W}: Jareth gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JARETH_LEONINE_TITAN,
        "Jareth, Leonine Titan",
        "{3}{W}{W}{W}",
        &["Cat", "Giant"],
        4,
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(7, 7),
        )
        .with_text("Whenever Jareth blocks, it gets +7/+7 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(
                    Objects::This,
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_text("{W}: Jareth gains protection from the color of your choice until end of turn."),
    )
}
