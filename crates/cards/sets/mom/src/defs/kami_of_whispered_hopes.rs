use crate::helpers::*;
use crate::ids::KAMI_OF_WHISPERED_HOPES;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kami of Whispered Hopes: If one or more +1/+1 counters would be put on a permanent you control, that many plus one +1/+1 counters are put on that permanent instead.
// {T}: Add X mana of any one color, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_WHISPERED_HOPES,
        "Kami of Whispered Hopes",
        "{2}{G}",
        &["Spirit"],
        1,
        1,
    )
    // Rules 614.1a / 122.6a: counters a permanent enters with too.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::CountersPut {
            on: ObjectFilter::permanent().you_control(),
            counter: Some(CounterKind::PlusOnePlusOne),
            by: Who::Any,
            on_players: None,
        },
        instead: Instead::Plus(Amount::Fixed(1)),
    }))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        restriction: None,
        rider: None,
        persistent: false,
    }))
}
