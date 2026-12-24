use crate::ids::VINCENTS_LIMIT_BREAK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vincent's Limit Break: Tiered (Choose one additional cost.)
// Until end of turn, target creature you control gains "When this creature dies, return it to the battlefield tapped under its owner's control" and has the chosen base power and toughness.
// • Galian Beast — {0} — 3/2.
// • Death Gigas — {1} — 5/2.
// • Hellmasker — {3} — 7/2.
pub fn card() -> CardDefinition {
    // Each mode is the whole shared text with its base power and toughness
    // (rule 613.4b, layer 7b).
    let mode = |cost, power| {
        (
            cost,
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::when_dies(Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    })
                    .with_text("When this creature dies, return it to the battlefield tapped under its owner's control"),
                ),
                Effect::set_base_power_toughness(Objects::Target(0), Amount::Fixed(power), Amount::Fixed(2), true),
            ]),
        )
    };
    CardDefinition::instant(VINCENTS_LIMIT_BREAK, "Vincent's Limit Break", "{1}{B}").tiered(vec![
        mode("{0}", 3),
        mode("{1}", 5),
        mode("{3}", 7),
    ])
}
