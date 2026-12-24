use crate::ids::OSTEOMANCER_ADEPT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Osteomancer Adept: Deathtouch
// {T}: Until end of turn, you may cast creature spells from your graveyard by foraging in addition to paying their other costs. If you cast a spell this way, that creature enters with a finality counter on it. (To forage, exile three cards from your graveyard or sacrifice a Food. If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OSTEOMANCER_ADEPT,
        "Osteomancer Adept",
        "{1}{B}",
        &["Squirrel", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::grant_player_abilities(vec![
                    // Rules 601.3 / 118.8 / 701.61a: forage paid in addition.
                    Ability::Static(StaticAbility::MayPlay {
                        exiled_instead_of_graveyard: false,
                        filter: ObjectFilter::card_in_graveyard()
                            .you_control()
                            .with_type(CardType::Creature),
                        cast_only: true,
                        free: false,
                        once_per_type: false,
                        condition: None,
                        additional_costs: vec![Cost::Forage],
                        life_for_mana_value: false,
                    }),
                    // Rule 122.1h: the finality counter, put on as it enters.
                    Ability::Static(StaticAbility::GrantToPlayedThisWay(Box::new(
                        Ability::Static(StaticAbility::EntersWithCounters {
                            filter: ObjectFilter::attached_self(),
                            counter: CounterKind::finality(),
                            count: 1.into(),
                            condition: None,
                        }),
                    ))),
                ]),
        )
        .with_text("{T}: Until end of turn, you may cast creature spells from your graveyard by foraging in addition to paying their other costs. If you cast a spell this way, that creature enters with a finality counter on it."),
    )
}
