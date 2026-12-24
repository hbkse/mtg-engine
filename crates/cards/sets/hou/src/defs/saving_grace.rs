use crate::helpers::*;
use crate::ids::SAVING_GRACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Saving Grace: Flash
// Enchant creature you control
// When this Aura enters, all damage that would be dealt this turn to you and permanents you control is dealt to enchanted creature instead.
// Enchanted creature gets +0/+3.
pub fn card() -> CardDefinition {
    let chosen = || ObjectFilter::creature().among(Objects::named("chosen"));
    CardDefinition::aura(
        SAVING_GRACE,
        "Saving Grace",
        "{1}{W}",
        creatures_you_control(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::attached(),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::Replace {
                        event: ProposedEvent::damage_to_player(Who::You, None, None),
                        instead: Instead::RedirectTo(chosen()),
                    }),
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
        .with_text("When this Aura enters, all damage that would be dealt this turn to you and permanents you control is dealt to enchanted creature instead."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
}
