use crate::ids::KROSAN_CONSTRICTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Krosan Constrictor: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// {T}: Target black creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_CONSTRICTOR,
        "Krosan Constrictor",
        "{3}{G}",
        &["Snake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Black),
            )],
            Effect::pump(0, -2, 0),
        )
        .with_text("{T}: Target black creature gets -2/-0 until end of turn."),
    )
}
