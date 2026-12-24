use crate::ids::DODECAPOD;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dodecapod: If a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield with two +1/+1 counters on it instead of putting it into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DODECAPOD, "Dodecapod", "{4}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        // Rules 614.1a / 701.9a: a replacement effect that works from the
        // hand; the card is still discarded.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Discarded {
                what: ObjectFilter::attached_self(),
                by_opponent: true,
            },
            instead: Instead::Effect(Box::new(
                Effect::put_onto_battlefield(Objects::This)
                    .with_entry_counters(CounterKind::PlusOnePlusOne, Amount::Fixed(2)),
            )),
        }))
}
