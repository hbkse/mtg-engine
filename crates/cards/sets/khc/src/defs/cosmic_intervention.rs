use crate::helpers::*;
use crate::ids::COSMIC_INTERVENTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cosmic Intervention: If a permanent you control would be put into a graveyard from the battlefield this turn, exile it instead. Return it to the battlefield under its owner's control at the beginning of the next end step.
// Foretell {1}{W} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    // Rule 603.7a: a delayed triggered ability for each permanent exiled.
    let return_it = at_next_end_step(Effect::PutOntoBattlefield {
        what: Objects::Triggering,
        owner_controls: true,
        under: None,
        attached_to: None,
        tapped: false,
        counters: vec![],
    });
    CardDefinition::instant(COSMIC_INTERVENTION, "Cosmic Intervention", "{3}{W}")
        .with_ability(Ability::foretell("{1}{W}"))
        .spell(
            vec![],
            // Rules 614.1a / 611.2c: also permanents that arrive later.
            Effect::this_turn_only(StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::permanent().you_control(),
                },
                instead: Instead::Then(Box::new(Instead::Exile), Box::new(return_it)),
            }),
        )
}
