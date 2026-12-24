use crate::helpers::*;
use crate::ids::CROMAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cromat: {W}{B}: Destroy target creature blocking or blocked by Cromat.
// {U}{R}: Cromat gains flying until end of turn.
// {B}{G}: Regenerate Cromat.
// {R}{W}: Cromat gets +1/+1 until end of turn.
// {G}{U}: Put Cromat on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CROMAT, "Cromat", "{W}{U}{B}{R}{G}", &["Illusion"], 5, 5)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{W}{B}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().in_combat_with_source(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{W}{B}: Destroy target creature blocking or blocked by Cromat."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}{R}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{U}{R}: Cromat gains flying until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}{G}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{B}{G}: Regenerate Cromat."),
        )
        .with_ability(
            Ability::activated(vec![mana("{R}{W}")], vec![], Effect::pump_self(1, 1))
                .with_text("{R}{W}: Cromat gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{G}{U}")],
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Top,
                },
            )
            .with_text("{G}{U}: Put Cromat on top of its owner's library."),
        )
}
