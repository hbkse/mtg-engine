use crate::helpers::{at_next_end_step, mana};
use crate::ids::ARCANE_ARTISAN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Arcane Artisan: {2}{U}, {T}: Target player draws a card, then exiles a card from their hand. If a creature card is exiled this way, that player creates a token that's a copy of that card.
// When this creature leaves the battlefield, exile all tokens created with it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCANE_ARTISAN,
        "Arcane Artisan",
        "{2}{U}",
        &["Human", "Wizard"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                Effect::choose_objects(
                    PlayerRef::Target(0),
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                    1,
                )
                .named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
                    },
                    Effect::seq(vec![
                        Effect::CreateTokenCopies {
                            of: Objects::named("exiled"),
                            count: Amount::Fixed(1),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: Some(PlayerRef::Target(0)),
                            except: Default::default(),
                            attached_to: None,
                            tapped: false,
                        }
                        .named("created"),
                        // Rule 607.2c: created with this creature.
                        Effect::Link(Objects::named("created")),
                    ]),
                ),
            ]),
        )
        .with_text("{2}{U}, {T}: Target player draws a card, then exiles a card from their hand. If a creature card is exiled this way, that player creates a token that's a copy of that card."),
    )
    // Tokens its ability creates after it left are exiled too, as long as
    // they're there when the end step begins.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            at_next_end_step(Effect::exile(Objects::LinkedToThis)),
        )
        .with_text("When this creature leaves the battlefield, exile all tokens created with it at the beginning of the next end step."),
    )
}
