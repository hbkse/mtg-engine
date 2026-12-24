use crate::helpers::*;
use crate::ids::DEATHRITE_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deathrite Shaman: {T}: Exile target land card from a graveyard. Add one mana of any color. (Activate only as an instant.)
// {B}, {T}: Exile target instant or sorcery card from a graveyard. Each opponent loses 2 life.
// {G}, {T}: Exile target creature card from a graveyard. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHRITE_SHAMAN,
        "Deathrite Shaman",
        "{B/G}",
        &["Elf", "Shaman"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            ]),
        )
        .with_text("{T}: Exile target land card from a graveyard. Add one mana of any color. (Activate only as an instant.)"),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                lose(2, PlayerRef::EachOpponent),
            ]),
        )
        .with_text("{B}, {T}: Exile target instant or sorcery card from a graveyard. Each opponent loses 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::gain_life(2)]),
        )
        .with_text("{G}, {T}: Exile target creature card from a graveyard. You gain 2 life."),
    )
}
