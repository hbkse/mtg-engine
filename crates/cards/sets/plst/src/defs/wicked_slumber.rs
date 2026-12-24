use crate::helpers::*;
use crate::ids::WICKED_SLUMBER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wicked Slumber: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Tap up to two target creatures. Put a stun counter on either of them. Then put a stun counter on either of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    // "Put a stun counter on either of them", chosen as it resolves.
    let stun_one = || {
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature().among_targets(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutCounters {
                on: Objects::named("chosen"),
                counter: stun(),
                count: Amount::Fixed(1),
            },
        ])
    };
    CardDefinition::instant(WICKED_SLUMBER, "Wicked Slumber", "{3}{U}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                stun_one(),
                stun_one(),
            ]),
        )
}
