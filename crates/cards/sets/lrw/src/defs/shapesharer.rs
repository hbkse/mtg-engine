use crate::helpers::*;
use crate::ids::SHAPESHARER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shapesharer: Changeling (This card is every creature type.)
// {2}{U}: Target Shapeshifter becomes a copy of target creature until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAPESHARER,
        "Shapesharer",
        "{1}{U}",
        &["Shapeshifter"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![
                TargetSpec::object(ObjectFilter::creature().subtype("Shapeshifter")),
                TargetSpec::creature().separate_word(),
            ],
            Effect::UntilYourNextTurn(Box::new(Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            })),
        )
        .with_text(
            "{2}{U}: Target Shapeshifter becomes a copy of target creature until your next turn.",
        ),
    )
}
