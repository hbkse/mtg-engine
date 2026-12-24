use crate::helpers::*;
use crate::ids::FLASH_CONSCRIPTION;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flash Conscription: Untap target creature and gain control of it until end of turn. That creature gains haste until end of turn. If {W} was spent to cast this spell, the creature gains "Whenever this creature deals combat damage, you gain that much life" until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASH_CONSCRIPTION, "Flash Conscription", "{5}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::when(
                spent(ManaType::White),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::triggered(
                        Trigger::deals_damage(
                            ObjectFilter::attached_self(),
                            Some(true),
                            DamageRecipient::Anything,
                        ),
                        vec![],
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::EventAmount,
                        },
                    )
                    .with_text(
                        "Whenever this creature deals combat damage, you gain that much life",
                    ),
                ),
            ),
        ]),
    )
}
