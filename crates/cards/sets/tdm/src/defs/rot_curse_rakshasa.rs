use crate::helpers::*;
use crate::ids::ROT_CURSE_RAKSHASA;
use mtg_engine_core::ability::{
    Cost,
    Keyword::{Decayed, Trample},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Rot-Curse Rakshasa: Trample
// Decayed (This creature can't block. When it attacks, sacrifice it at end of combat.)
// Renew — {X}{B}{B}, Exile this card from your graveyard: Put a decayed counter on each of X target creatures. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROT_CURSE_RAKSHASA,
        "Rot-Curse Rakshasa",
        "{1}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_keywords(&[Trample, Decayed])
    .with_ability(
        from_graveyard(
            vec![mana("{X}{B}{B}"), Cost::ExileThis],
            vec![TargetSpec::creature().exactly(Amount::X)],
            // Rule 122.1b: a decayed counter gives the creature decayed.
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::Named("decayed".into()),
                count: Amount::Fixed(1),
            },
            true,
        )
        .with_text("Renew — {X}{B}{B}, Exile this card from your graveyard: Put a decayed counter on each of X target creatures. Activate only as a sorcery."),
    )
}
