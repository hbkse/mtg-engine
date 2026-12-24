use crate::helpers::*;
use crate::ids::KNIGHT_OF_VALOR;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Knight of Valor: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {1}{W}: Each creature without flanking blocking this creature gets -1/-1 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_VALOR,
        "Knight of Valor",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{1}{W}")],
            vec![],
            Effect::pump(
                Objects::Matching(
                    ObjectFilter::creature()
                        .in_combat_with_source()
                        .except(ObjectFilter::creature().attacking())
                        .with_keyword_ability(KeywordAbility::Flanking, false),
                ),
                -1,
                -1,
            ),
        )
        .with_text("{1}{W}: Each creature without flanking blocking this creature gets -1/-1 until end of turn. Activate only once each turn."),
    )
}
