use crate::helpers::*;
use crate::ids::RUNE_TAIL_KITSUNE_ASCENDANT_RUNE_TAILS_ESSENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::PreventionAmount;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Rune-Tail, Kitsune Ascendant: When you have 30 or more life, flip Rune-Tail.
// // Rune-Tail's Essence: Prevent all damage that would be dealt to creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNE_TAIL_KITSUNE_ASCENDANT_RUNE_TAILS_ESSENCE,
        "Rune-Tail, Kitsune Ascendant",
        "{2}{W}",
        &["Fox", "Monk"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 30,
            }),
            vec![],
            Effect::Flip(Objects::This),
        )
        .with_text("When you have 30 or more life, flip Rune-Tail."),
    )
    .flips_into(
        CardDefinition::enchantment(
            RUNE_TAIL_KITSUNE_ASCENDANT_RUNE_TAILS_ESSENCE,
            "Rune-Tail's Essence",
            "",
        )
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(creatures_you_control()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: None,
        })),
    )
}
