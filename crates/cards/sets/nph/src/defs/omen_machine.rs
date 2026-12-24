use crate::ids::OMEN_MACHINE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Omen Machine: Players can't draw cards.
// At the beginning of each player's draw step, that player exiles the top card of their library. If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it without paying its mana cost if able.
// Rule 118.8c: "if able" doesn't make them use hidden cards for a
// mandatory additional cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OMEN_MACHINE, "Omen Machine", "{6}")
        .with_ability(mtg_engine_core::ability::Ability::Static(
            mtg_engine_core::ability::StaticAbility::cant_draw(Who::Any),
        ))
        .with_ability(
            mtg_engine_core::ability::Ability::triggered(
                mtg_engine_core::ability::Trigger::step_begins(
                    mtg_engine_core::turn::Step::Draw,
                    mtg_engine_core::ability::Who::Any,
                ),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Triggering,
                        count: Box::new(mtg_engine_core::effect::Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::if_else(
                        mtg_engine_core::effect::Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(mtg_engine_core::card::CardType::Land),
                        },
                        // Rule 608.2c: that player puts it there.
                        Effect::performed_by(
                            PlayerRef::ThatPlayer,
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![],
                            },
                        ),
                        Effect::CastIfAble {
less: 0,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                            what: Objects::named("exiled"),
                            player: PlayerRef::Triggering,
                            free: true,
                            optional: false,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of each player's draw step, that player exiles the top card of their library. If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it without paying its mana cost if able."),
        )
}
