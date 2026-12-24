use crate::ids::ISENGARD_UNLEASHED;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Isengard Unleashed: Damage can't be prevented this turn. If a source you control would deal damage this turn to an opponent or a permanent an opponent controls, it deals triple that damage instead.
// Flashback {4}{R}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ISENGARD_UNLEASHED, "Isengard Unleashed", "{2}{R}{R}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
                // Rules 614.1a / 611.2a: a replacement the player has this
                // turn; two of them multiply by nine.
                Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Replace {
                        event: ProposedEvent::DamageDealt {
                            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                            opponents_only: true,
                            to_player: None,
                            combat: None,
                            to: None,
                        },
                        instead: Instead::Triple,
                    },
                ),
            ]),
        )
        .with_ability(Ability::flashback("{4}{R}{R}{R}"))
}
