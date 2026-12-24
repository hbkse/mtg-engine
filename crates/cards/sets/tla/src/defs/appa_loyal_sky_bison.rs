use crate::ids::APPA_LOYAL_SKY_BISON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Appa, Loyal Sky Bison: Flying
// Whenever Appa enters or attacks, choose one —
// • Target creature you control gains flying until end of turn.
// • Airbend another target nonland permanent you control. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPA_LOYAL_SKY_BISON,
        "Appa, Loyal Sky Bison",
        "{4}{W}{W}",
        &["Bison", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            None,
            vec![
                (
                    vec![TargetSpec::creature().you_control()],
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                ),
                (
                    vec![
                        TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land))
                            .you_control()
                            .other(),
                    ],
                    Effect::airbend(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("Whenever Appa enters or attacks, choose one —\n• Target creature you control gains flying until end of turn.\n• Airbend another target nonland permanent you control. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
    )
}
