use crate::ids::REENACT_THE_CRIME;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reenact the Crime: Exile target nonland card in a graveyard that was put there from anywhere this turn. Copy it. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REENACT_THE_CRIME, "Reenact the Crime", "{1}{U}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .not_type(CardType::Land)
                .entered_zone_this_turn(),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::cast_copy_of(Objects::named("exiled"), true),
        ]),
    )
}
