use crate::ids::INSULT_INJURY;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// Insult // Injury
// Insult ({2}{R}, Sorcery): Damage can't be prevented this turn. If a source you control would deal damage this turn, it deals double that damage instead.
// Injury ({2}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Injury deals 2 damage to target creature and 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    let id = INSULT_INJURY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Insult", "{2}{R}").spell(
            vec![],
            Effect::seq(vec![
                Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
                // Rules 614.1a / 611.2a: a replacement the player has this
                // turn.
                Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Replace {
                        event: ProposedEvent::DamageDealt {
                            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                            opponents_only: false,
                            to_player: None,
                            combat: None,
                            to: None,
                        },
                        instead: Instead::Double,
                    },
                ),
            ]),
        ),
        CardDefinition::sorcery(id, "Injury", "{2}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![
                    TargetSpec::creature(),
                    TargetSpec::player_or_planeswalker().separate_word(),
                ],
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(2)),
                        (DamageTo::Target(1), Amount::Fixed(2)),
                    ],
                ),
            ),
    )
}
