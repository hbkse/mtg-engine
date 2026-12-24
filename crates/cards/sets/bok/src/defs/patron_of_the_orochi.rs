use crate::ids::PATRON_OF_THE_OROCHI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Patron of the Orochi: Snake offering (You may cast this spell any time you could cast an instant by sacrificing a Snake and paying the difference in mana costs between this and the sacrificed Snake. Mana cost includes color.)
// {T}: Untap all Forests and all green creatures. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_OROCHI,
        "Patron of the Orochi",
        "{6}{G}{G}",
        &["Spirit"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::offering(
        ObjectFilter::permanent().subtype("Snake"),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Untap(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().subtype("Forest"),
                ObjectFilter::creature().color(Color::Green),
            ]))),
        )
        .activate_only_once_each_turn()
        .with_text("{T}: Untap all Forests and all green creatures. Activate only once each turn."),
    )
}
