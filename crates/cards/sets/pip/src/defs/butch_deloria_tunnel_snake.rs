use crate::helpers::*;
use crate::ids::BUTCH_DELORIA_TUNNEL_SNAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Butch DeLoria, Tunnel Snake: Menace (This creature can't be blocked except by two or more creatures.)
// Tunnel Snakes Rule! — Whenever Butch DeLoria attacks, it gets +1/+1 until end of turn for each other Rogue and/or Snake you control.
// {1}{B}: Put a menace counter on another target creature. It becomes a Rogue in addition to its other types.
pub fn card() -> CardDefinition {
    let others = count(ObjectFilter::permanent().you_control().other().any_of(vec![
        ObjectFilter::permanent().subtype("Rogue"),
        ObjectFilter::permanent().subtype("Snake"),
    ]));
    CardDefinition::creature(BUTCH_DELORIA_TUNNEL_SNAKE, "Butch DeLoria, Tunnel Snake", "{1}{B}", &["Human", "Rogue"], 2, 2)
.legendary()
.with_keywords(&[Keyword::Menace])
.with_ability(
    Ability::when_attacks(Effect::Pump {
        what: Objects::This,
        power: others.clone(),
        toughness: others,
    })
    .with_text("Tunnel Snakes Rule! — Whenever Butch DeLoria attacks, it gets +1/+1 until end of turn for each other Rogue and/or Snake you control."),
)
.with_ability(
    Ability::activated(
        vec![mana("{1}{B}")],
        vec![TargetSpec::creature().other()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), named("menace"), 1),
            // Rules 611.2a / 205.1b: no duration, added to its types.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_subtypes: vec!["Rogue".into()],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ]),
    )
    .with_text("{1}{B}: Put a menace counter on another target creature. It becomes a Rogue in addition to its other types."),
)
}
