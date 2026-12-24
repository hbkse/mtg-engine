use crate::helpers::*;
use crate::ids::HELAS_ARCANUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hela's Arcanum: Choose up to five {P} worth of modes. You may choose the same mode more than once.
// {P} — Target creature gets +1/+0 and gains deathtouch until end of turn.
// {P}{P} — Until end of turn, target creature gains "When this creature dies, return it to the battlefield tapped under its owner's control."
// {P}{P}{P} — Destroy each non-Zombie creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HELAS_ARCANUM, "Hela's Arcanum", "{3}{B}{B}")
        .with_subtypes(&["Arcane"])
        .pawprint_modes(
            5,
            vec![
                (
                    1,
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        Effect::pump(0, 1, 0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    ]),
                ),
                (
                    2,
                    vec![TargetSpec::creature()],
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::triggered(
                            Trigger::dies(ObjectFilter::attached_self()),
                            vec![],
                            Effect::PutOntoBattlefield {
                                what: Objects::This,
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: true,
                                counters: vec![],
                            },
                        )
                        .with_text("When this creature dies, return it to the battlefield tapped under its owner's control."),
                    ),
                ),
                (
                    3,
                    vec![],
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature().not_subtype("Zombie").max_power(3),
                    )),
                ),
            ],
        )
}
