use crate::helpers::*;
use crate::ids::SAREVOKS_TOME;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ExileUntil, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sarevok's Tome: When this artifact enters, you take the initiative.
// {T}: Add {C}. If you have the initiative, add {C}{C} instead.
// {3}, {T}: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost. Activate only if you've completed a dungeon.
pub fn card() -> CardDefinition {
    let colorless = |n| Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless; n]));
    CardDefinition::artifact(SAREVOKS_TOME, "Sarevok's Tome", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::when_enters(Effect::take_the_initiative())
                .with_text("When this artifact enters, you take the initiative."),
        )
        .with_ability(tap_mana_ability(Effect::if_else(
            Condition::you_have_the_initiative(),
            colorless(2),
            colorless(1),
        )))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::completed_dungeon(None)),
                ..ActivatedAbility::new(
                    vec![mana("{3}"), Cost::Tap],
                    vec![],
                    Effect::seq(vec![
                        Effect::ExileFromTopUntil {
                            player: PlayerRef::Controller,
                            until: ExileUntil::Matching(
                                ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                            ),
                            with_source: false,
                        }
                        .named("exiled"),
                        Effect::may_cast(
                            Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .among(Objects::named("exiled"))
                                    .not_type(CardType::Land),
                            ),
                            true,
                        ),
                    ]),
                )
            })
            .with_text("{3}, {T}: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost. Activate only if you've completed a dungeon."),
        )
}
