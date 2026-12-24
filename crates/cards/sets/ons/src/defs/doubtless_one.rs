use crate::helpers::*;
use crate::ids::DOUBTLESS_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Doubtless One: Doubtless One's power and toughness are each equal to the number of Clerics on the battlefield.
// Whenever this creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOUBTLESS_ONE,
        "Doubtless One",
        "{3}{W}",
        &["Cleric", "Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(power_and_toughness_equal(number_of("Cleric")))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
}
