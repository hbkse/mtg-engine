use crate::helpers::*;
use crate::ids::AUGMENTER_PUGILIST_ECHOING_EQUATION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Augmenter Pugilist: Trample
// As long as you control eight or more lands, this creature gets +5/+5.
// // Echoing Equation: Choose target creature you control. Each other creature you control becomes a copy of it until end of turn, except those creatures aren't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUGMENTER_PUGILIST_ECHOING_EQUATION,
        "Augmenter Pugilist",
        "{1}{G}{G}",
        &["Troll", "Druid"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(5),
            toughness: Amount::Fixed(5),
        },
    ))
    .with_modal_back_face(
        CardDefinition::sorcery(
            AUGMENTER_PUGILIST_ECHOING_EQUATION,
            "Echoing Equation",
            "{3}{U}{U}",
        )
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::BecomeCopy {
                what: Objects::Matching(creatures_you_control().other_than_target(0)),
                of: Objects::Target(0),
                except: CopyExceptions {
                    not_legendary: true,
                    ..Default::default()
                },
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ),
    )
}
