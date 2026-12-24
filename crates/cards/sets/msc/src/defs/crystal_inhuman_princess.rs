use crate::helpers::*;
use crate::ids::CRYSTAL_INHUMAN_PRINCESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;

// Crystal, Inhuman Princess: Flying
// Whenever you cast a noncreature spell, Crystal deals X damage to each opponent, where X is the number of colors that spell is.
// {T}: Add {R}, {G}, {W}, or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTAL_INHUMAN_PRINCESS,
        "Crystal, Inhuman Princess",
        "{1}{R}{G}",
        &["Inhuman", "Noble", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            // Rule 608.2h: as the spell is, or as it last existed on the
            // stack.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ColorCount,
                },
            },
        )
        .with_text("Whenever you cast a noncreature spell, Crystal deals X damage to each opponent, where X is the number of colors that spell is."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Red,
        ManaType::Green,
        ManaType::White,
        ManaType::Blue,
    ]))
}
