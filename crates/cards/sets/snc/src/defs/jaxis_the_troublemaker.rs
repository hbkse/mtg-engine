use crate::helpers::*;
use crate::ids::JAXIS_THE_TROUBLEMAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::TargetSpec;

// Jaxis, the Troublemaker: {R}, {T}, Discard a card: Create a token that's a copy of another target creature you control. It gains haste and "When this token dies, draw a card." Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
// Blitz {1}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    // Rule 611.2c: "it gains" is an effect on the token, not part of its
    // copiable values (707.9b), and lasts indefinitely.
    let gains = |ability: Ability| Effect::Continuous {
        what: Objects::named("created"),
        kind: ContinuousEffectKind::GainAbility(Box::new(ability)),
        until_end_of_turn: false,
    };
    let draw = Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
        .with_text("When this token dies, draw a card.");
    CardDefinition::creature(
        JAXIS_THE_TROUBLEMAKER,
        "Jaxis, the Troublemaker",
        "{3}{R}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
}.named("created"),
                // Rule 603.7c: the delayed ability refers to every token
                // created (two with a token doubler), the objects it was
                // created about.
                Effect::delayed(DelayedAt::NextEndStep, Effect::sacrifice(Objects::named("created"))),
                gains(Ability::Keyword(Keyword::Haste)),
                gains(draw),
            ]),
            true,
            false,
            None,
        )
        .with_text("{R}, {T}, Discard a card: Create a token that's a copy of another target creature you control. It gains haste and \"When this token dies, draw a card.\" Sacrifice it at the beginning of the next end step. Activate only as a sorcery."),
    )
    .blitz("{1}{R}")
}
