use crate::helpers::*;
use crate::ids::OMNATH_LOCUS_OF_THE_VOID;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Omnath, Locus of the Void: Omnath gets +1/+1 for each unspent mana you have.
// If you would lose unspent mana, that mana becomes colorless instead.
// Landfall — Whenever a land you control enters, add {C}{C}.
pub fn card() -> CardDefinition {
    let unspent = || Amount::UnspentManaOf(PlayerRef::Controller);
    CardDefinition::creature(
        OMNATH_LOCUS_OF_THE_VOID,
        "Omnath, Locus of the Void",
        "{7}",
        &["Elemental"],
        6,
        6,
    )
    .legendary()
    // Rule 106.4.
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: unspent(),
        toughness: unspent(),
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LoseUnspentMana { who: Who::You },
        instead: Instead::BecomeMana(ManaType::Colorless),
    }))
    .with_ability(
        // Rule 605.1b: it doesn't trigger from a mana ability, so it uses
        // the stack.
        Ability::triggered(
            landfall(),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        )
        .with_text("Landfall — Whenever a land you control enters, add {C}{C}."),
    )
}
