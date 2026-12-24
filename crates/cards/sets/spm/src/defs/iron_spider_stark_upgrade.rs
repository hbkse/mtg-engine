use crate::helpers::*;
use crate::ids::IRON_SPIDER_STARK_UPGRADE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Iron Spider, Stark Upgrade: Vigilance
// {T}: Put a +1/+1 counter on each artifact creature and/or Vehicle you control.
// {2}, Remove two +1/+1 counters from among artifacts you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_SPIDER_STARK_UPGRADE,
        "Iron Spider, Stark Upgrade",
        "{3}",
        &["Spider", "Hero"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                    ObjectFilter::permanent().subtype("Vehicle"),
                ]),
            )),
        )
        .with_text(
            "{T}: Put a +1/+1 counter on each artifact creature and/or Vehicle you control.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::remove_counters_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                    CounterKind::PlusOnePlusOne,
                    2,
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Remove two +1/+1 counters from among artifacts you control: Draw a card."),
    )
}
