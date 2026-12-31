use crate::ids::KARGAN_INTIMIDATOR;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, Keyword, Restriction, SpellMode, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kargan Intimidator: Cowards can't block Warriors.
// {1}: Choose one that hasn't been chosen this turn —
// • This creature gets +1/+1 until end of turn.
// • Target creature becomes a Coward until end of turn.
// • Target Warrior gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARGAN_INTIMIDATOR,
        "Kargan Intimidator",
        "{1}{R}",
        &["Human", "Warrior"],
        3,
        1,
    )
    // Rule 509.1b: a restriction on blocking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().subtype("Coward"),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::permanent().subtype("Warrior")),
    }))
    // Rule 700.2: a mode can't be chosen twice in a turn.
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![], Effect::pump_self(1, 1)),
                // Rule 205.1b: it becomes a Coward instead of its other
                // creature types.
                SpellMode::new(
                    vec![TargetSpec::creature()],
                    Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_creature_types: true,
                            add_subtypes: vec!["Coward".into()],
                            ..Default::default()
                        }),
                    ),
                ),
                SpellMode::new(
                    vec![TargetSpec::object(ObjectFilter::permanent().subtype("Warrior"))],
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ),
            ],
            ..ActivatedAbility::new(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .modes_once_each_turn()
        .with_text("{1}: Choose one that hasn't been chosen this turn —\n• This creature gets +1/+1 until end of turn.\n• Target creature becomes a Coward until end of turn.\n• Target Warrior gains trample until end of turn."),
    )
}
