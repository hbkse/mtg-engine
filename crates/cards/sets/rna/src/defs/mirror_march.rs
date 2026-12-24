use crate::helpers::*;
use crate::ids::MIRROR_MARCH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};

// Mirror March: Whenever a nontoken creature you control enters, flip a coin until you lose a flip. For each flip you won, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIRROR_MARCH, "Mirror March", "{5}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false)),
            vec![],
            Effect::seq(vec![
                // Rule 705.2: "wins" is the flips won; the tokens are
                // created together once the flipping ends.
                Effect::flip_coins_until_lost(PlayerRef::Controller).named("wins"),
                // Rule 707.2: copies of the entering creature.
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Triggering,
                    count: Amount::named("wins"),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
}.named("created"),
                // Rule 603.7c: "them" are the tokens created.
                Effect::delayed(DelayedAt::NextEndStep, Effect::exile(Objects::named("created"))),
                Effect::Continuous {
                    what: Objects::named("created"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Haste))),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("Whenever a nontoken creature you control enters, flip a coin until you lose a flip. For each flip you won, create a token that's a copy of that creature. Those tokens gain haste. Exile them at the beginning of the next end step."),
    )
}
