use crate::helpers::*;
use crate::ids::ILL_TEMPERED_LONER_HOWLPACK_AVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ill-Tempered Loner: Whenever this creature is dealt damage, it deals that much damage to any target.
// {1}{R}: This creature gets +2/+0 until end of turn.
// Daybound
// // Howlpack Avenger: Whenever a permanent you control is dealt damage, this creature deals that much damage to any target.
// {1}{R}: This creature gets +2/+0 until end of turn.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(ILL_TEMPERED_LONER_HOWLPACK_AVENGER, "Ill-Tempered Loner", "{2}{R}{R}", &["Human", "Werewolf"], 3, 3)
    .with_ability(Ability::triggered(
        Trigger::dealt_damage(ObjectFilter::attached_self()),
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::EventAmount,
        },
    )
    .with_text("Whenever this creature is dealt damage, it deals that much damage to any target."))
    .with_ability(Ability::activated(
        vec![mana("{1}{R}")],
        vec![],
        Effect::pump_self(2, 0),
    )
    .with_text("{1}{R}: This creature gets +2/+0 until end of turn."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(ILL_TEMPERED_LONER_HOWLPACK_AVENGER, "Howlpack Avenger", "", &["Werewolf"], 4, 4)
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::triggered(
        Trigger::dealt_damage(ObjectFilter::permanent().you_control()),
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::EventAmount,
        },
    )
    .with_text("Whenever a permanent you control is dealt damage, this creature deals that much damage to any target."))
        .with_ability(Ability::activated(
        vec![mana("{1}{R}")],
        vec![],
        Effect::pump_self(2, 0),
    )
    .with_text("{1}{R}: This creature gets +2/+0 until end of turn."))
        .with_ability(Ability::nightbound())
    )
}
