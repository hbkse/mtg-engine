use crate::helpers::*;
use crate::ids::GIANT_SLUG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Giant Slug: {5}: At the beginning of your next upkeep, choose a basic land type. This creature gains landwalk of the chosen type until the end of that turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_SLUG, "Giant Slug", "{1}{B}", &["Slug"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![],
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::gain_ability(
                        Objects::This,
                        Ability::landwalk(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .chosen_type(),
                        ),
                    ),
                ]),
            ),
        )
        .with_text("{5}: At the beginning of your next upkeep, choose a basic land type. This creature gains landwalk of the chosen type until the end of that turn."),
    )
}
