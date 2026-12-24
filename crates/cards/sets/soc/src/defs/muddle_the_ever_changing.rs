use crate::ids::MUDDLE_THE_EVER_CHANGING;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Muddle, the Ever-Changing: Whenever you cast an instant or sorcery spell, Muddle becomes a copy of up to one target nonlegendary creature you control until end of turn, except it has myriad. (Whenever it attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUDDLE_THE_EVER_CHANGING,
        "Muddle, the Ever-Changing",
        "{2}{U}{R}",
        &["Elemental", "Otter", "Shapeshifter"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_supertype(Supertype::Legendary)
                    .you_control(),
            )
            .optional()],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    add_abilities: vec![Ability::myriad()],
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, Muddle becomes a copy of up to one target nonlegendary creature you control until end of turn, except it has myriad."),
    )
}
