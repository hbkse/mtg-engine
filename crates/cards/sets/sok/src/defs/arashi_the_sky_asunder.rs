use crate::helpers::*;
use crate::ids::ARASHI_THE_SKY_ASUNDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Arashi, the Sky Asunder: {X}{G}, {T}: Arashi deals X damage to target creature with flying.
// Channel — {X}{G}{G}, Discard this card: It deals X damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARASHI_THE_SKY_ASUNDER,
        "Arashi, the Sky Asunder",
        "{3}{G}{G}",
        &["Spirit"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{X}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{X}{G}, {T}: Arashi deals X damage to target creature with flying."),
    )
    .with_ability(channel(
        "{X}{G}{G}",
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            amount: Amount::X,
        },
        "Channel — {X}{G}{G}, Discard this card: It deals X damage to each creature with flying.",
    ))
}
