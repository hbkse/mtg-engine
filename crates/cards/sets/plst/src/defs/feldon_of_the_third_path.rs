use crate::helpers::*;
use crate::ids::FELDON_OF_THE_THIRD_PATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Feldon of the Third Path: {2}{R}, {T}: Create a token that's a copy of target creature card in your graveyard, except it's an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FELDON_OF_THE_THIRD_PATH, "Feldon of the Third Path", "{1}{R}{R}", &["Human", "Artificer"], 2, 3)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                // Rule 707.9b: the exception is part of the copiable values.
                token_copy(
                    Objects::Target(0),
                    CopyExceptions {
                        add_types: vec![CardType::Artifact],
                        ..Default::default()
                    },
                )
                .named("created"),
                // "It gains haste": this ability's effect, not a copy
                // exception (611.2a: it lasts).
                gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("{2}{R}, {T}: Create a token that's a copy of target creature card in your graveyard, except it's an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
