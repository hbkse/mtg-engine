use crate::helpers::*;
use crate::ids::UNSTABLE_GLYPHBRIDGE_SANDSWIRL_WANDERGLYPH;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Unstable Glyphbridge: When this artifact enters, if you cast it, for each player, choose a creature with power 2 or less that player controls. Then destroy all creatures except creatures chosen this way.
// Craft with artifact {3}{W}{W} ({3}{W}{W}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Sandswirl Wanderglyph: Flying
// Whenever an opponent casts a spell during their turn, they can't attack you or planeswalkers you control this turn.
// Each opponent who attacked you or a planeswalker you control this turn can't cast spells.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        UNSTABLE_GLYPHBRIDGE_SANDSWIRL_WANDERGLYPH,
        "Unstable Glyphbridge",
        "{3}{W}{W}",
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature()
                            .max_power(2)
                            .controlled_by_that_player(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().other_than(Objects::named("chosen")),
                )),
            ]),
        )
        .with_text("When this artifact enters, if you cast it, for each player, choose a creature with power 2 or less that player controls. Then destroy all creatures except creatures chosen this way."),
    )
    .with_ability(craft_with("artifact", CardType::Artifact, "{3}{W}{W}"))
    .with_back_face(
        CardDefinition::creature(
            UNSTABLE_GLYPHBRIDGE_SANDSWIRL_WANDERGLYPH,
            "Sandswirl Wanderglyph",
            "",
            &["Golem"],
            5,
            3,
        )
        .also_type(CardType::Artifact)
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Flying])
        // During their turn: in a two-player game, any turn but yours.
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::casts(Who::Opponent, ObjectFilter::spell())),
                    condition: Condition::Not(Box::new(Condition::YourTurn)),
                },
                vec![],
                Effect::player_gets(
                    PlayerRef::Triggering,
                    // Rule 508.1c: "you" is the Wanderglyph's controller,
                    // an opponent of the restricted player.
                    StaticAbility::Restriction {
                        filter: ObjectFilter::creature().you_control(),
                        restriction: Restriction::cant_attack_player_or_planeswalkers(
                            Who::Opponent,
                        ),
                    },
                ),
            )
            .with_text("Whenever an opponent casts a spell during their turn, they can't attack you or planeswalkers you control this turn."),
        )
        .with_ability(Ability::as_long_as(
            Condition::happened_this_turn(
                EventFilter::attacked(Who::Opponent)
                    .with(EventPredicate::AttackedPlayerOrTheirPlaneswalker(Who::You)),
            ),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell(),
                casters: Who::Opponent,
            },
        )),
    )
}
