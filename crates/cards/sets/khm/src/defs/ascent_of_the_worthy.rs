use crate::helpers::*;
use crate::ids::ASCENT_OF_THE_WORTHY;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ascent of the Worthy: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Choose a creature you control. Until your next turn, all damage that would be dealt to creatures you control is dealt to that creature instead.
// III — Return target creature card from your graveyard to the battlefield with a flying counter on it. That creature is an Angel Warrior in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ASCENT_OF_THE_WORTHY, "Ascent of the Worthy", "{1}{W}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: creatures_you_control(),
                        count: Amount::Fixed(1),
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                        Ability::Static(StaticAbility::Replace {
                            event: ProposedEvent::DamageDealt {
                                to: Some(creatures_you_control()),
                                source: ObjectFilter::in_zone(FilterZone::Any),
                                opponents_only: false,
                                to_player: None,
                                combat: None,
                            },
                            instead: Instead::RedirectTo(
                                ObjectFilter::creature().among(Objects::named("chosen")),
                            ),
                        }),
                    ]))),
                ]),
            )
            .with_text("I, II — Choose a creature you control. Until your next turn, all damage that would be dealt to creatures you control is dealt to that creature instead."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::seq(vec![
                    // Rule 611.2e: it enters as an Angel Warrior.
                    Effect::EntersWith {
                        what: Objects::Target(0),
                        changes: CharacteristicChanges {
                            add_subtypes: strings(&["Angel", "Warrior"]),
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(named("flying"), Amount::Fixed(1))],
                    },
                ]),
            )
            .with_text("III — Return target creature card from your graveyard to the battlefield with a flying counter on it. That creature is an Angel Warrior in addition to its other types."),
        )
}
