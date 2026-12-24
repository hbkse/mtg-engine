use crate::ids::LAMMASTIDE_WEAVE;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lammastide Weave: Choose a card name, then target player mills a card. If a card with the chosen name was milled this way, you gain life equal to its mana value.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAMMASTIDE_WEAVE, "Lammastide Weave", "{1}{G}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            }
            .named("milled"),
            // Rules 701.17c-d: every milled card with that name, wherever it
            // went.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("milled"))
                            .chosen_name(),
                    ),
                    what: Aggregate::TotalManaValue,
                },
            },
            Effect::draw(1),
        ]),
    )
}
