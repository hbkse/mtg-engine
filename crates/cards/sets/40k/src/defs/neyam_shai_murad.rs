use crate::helpers::*;
use crate::ids::NEYAM_SHAI_MURAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, TargetSpec};

// Neyam Shai Murad: Rogue Trader — Whenever Neyam Shai Murad deals combat damage to a player, you may have that player return target permanent card from their graveyard to their hand. If you do, that player chooses a permanent card in your graveyard, then you put it onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEYAM_SHAI_MURAD, "Neyam Shai Murad", "{2}{W}{B}", &["Human", "Rogue"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(permanent_card(FilterZone::Graveyard).owned_by(ControllerFilter::TriggeringPlayer))],
                may(Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                    Effect::when(
                        Condition::AmountAtLeast { amount: Amount::named("returned"), n: 1 },
                        Effect::seq(vec![
                            Effect::choose_objects(PlayerRef::Triggering, permanent_card(FilterZone::Graveyard).you_own(), 1).named("chosen"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("chosen"),
                                owner_controls: false,
                                tapped: false,
                                counters: vec![],
                                under: Some(PlayerRef::Controller),
                                attached_to: None,
                            },
                        ]),
                    ),
                ])),
            )
            .with_text("Rogue Trader — Whenever Neyam Shai Murad deals combat damage to a player, you may have that player return target permanent card from their graveyard to their hand. If you do, that player chooses a permanent card in your graveyard, then you put it onto the battlefield under your control."),
        )
}
