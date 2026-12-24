use crate::helpers::*;
use crate::ids::GIDEONS_SACRIFICE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gideon's Sacrifice: Choose a creature or planeswalker you control. All damage that would be dealt this turn to you and permanents you control is dealt to the chosen permanent instead (if it's still on the battlefield).
pub fn card() -> CardDefinition {
    let chosen = || creature_or_planeswalker().among(Objects::named("chosen"));
    CardDefinition::instant(GIDEONS_SACRIFICE, "Gideon's Sacrifice", "{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: creature_or_planeswalker().you_control(),
                count: Amount::Fixed(1),
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::grant_player_abilities(vec![
                // Damage to you.
                Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::damage_to_player(Who::You, None, None),
                    instead: Instead::RedirectTo(chosen()),
                }),
                // Damage to permanents you control.
                Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::DamageDealt {
                        to: Some(ObjectFilter::permanent().you_control()),
                        source: ObjectFilter::in_zone(FilterZone::Any),
                        opponents_only: false,
                        to_player: None,
                        combat: None,
                    },
                    instead: Instead::RedirectTo(chosen()),
                }),
            ]),
        ]),
    )
}
