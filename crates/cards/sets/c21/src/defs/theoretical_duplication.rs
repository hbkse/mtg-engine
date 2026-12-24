use crate::helpers::*;
use crate::ids::THEORETICAL_DUPLICATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Theoretical Duplication: Whenever a nontoken creature an opponent controls enters this turn, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THEORETICAL_DUPLICATION, "Theoretical Duplication", "{2}{U}").spell(
        vec![],
        // Rule 603.7b: it triggers each time until the turn ends.
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::enters(
                ObjectFilter::creature().token(false).opponent_controls(),
            ))),
            Effect::CreateTokenCopies {
                of: Objects::Triggering,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
                tapped: false,
                attached_to: None,
            },
        ),
    )
}
