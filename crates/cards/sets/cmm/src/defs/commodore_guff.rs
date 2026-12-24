use crate::helpers::*;
use crate::ids::COMMODORE_GUFF;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Commodore Guff: At the beginning of your end step, put a loyalty counter on another target planeswalker you control.
// +1: Create a 1/1 red Wizard creature token with "{T}: Add {R}. Spend this mana only to cast a planeswalker spell."
// −3: You draw X cards and Commodore Guff deals X damage to each opponent, where X is the number of planeswalkers you control.
// Commodore Guff can be your commander.
pub fn card() -> CardDefinition {
    let x = || count(planeswalkers_you_control());
    CardDefinition::planeswalker(COMMODORE_GUFF, "Commodore Guff", "{1}{U}{R}{W}", "Guff", 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(planeswalkers_you_control().other())],
                put_counters(Objects::Target(0), CounterKind::Loyalty, 1),
            )
            .with_text("At the beginning of your end step, put a loyalty counter on another target planeswalker you control."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::create_tokens(token("cmm", token_ids::WIZARD_1_1_RED), 1),
            )
            .with_text("+1: Create a 1/1 red Wizard creature token with \"{T}: Add {R}. Spend this mana only to cast a planeswalker spell.\""),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: x(),
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: x(),
                    },
                ]),
            )
            .with_text("−3: You draw X cards and Commodore Guff deals X damage to each opponent, where X is the number of planeswalkers you control."),
        )
}
