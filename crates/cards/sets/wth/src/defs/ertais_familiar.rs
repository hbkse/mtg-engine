use crate::helpers::*;
use crate::ids::ERTAIS_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ertai's Familiar: Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// When this creature phases out or leaves the battlefield, mill three cards.
// {U}: Until your next upkeep, this creature can't phase out.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERTAIS_FAMILIAR,
        "Ertai's Familiar",
        "{1}{U}",
        &["Illusion"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Phasing])
    .with_ability(
        Ability::triggered(
            // Rules 603.10a-b: both look back in time.
            Trigger::AnyOf(vec![
                Trigger::phases_out(ObjectFilter::attached_self()),
                Trigger::this_leaves(),
            ]),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        )
        .with_text("When this creature phases out or leaves the battlefield, mill three cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilYourNextUpkeep,
                effect: Box::new(Effect::restrict(Objects::This, Restriction::CantPhaseOut)),
            },
        )
        .with_text("{U}: Until your next upkeep, this creature can't phase out."),
    )
}
