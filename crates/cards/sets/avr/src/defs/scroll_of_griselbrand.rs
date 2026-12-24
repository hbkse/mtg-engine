use crate::helpers::*;
use crate::ids::SCROLL_OF_GRISELBRAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scroll of Griselbrand: {1}, Sacrifice this artifact: Target opponent discards a card. If you control a Demon, that player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCROLL_OF_GRISELBRAND, "Scroll of Griselbrand", "{1}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Demon")),
                    lose(3, PlayerRef::Target(0)),
                ),
            ]),
        )
        .with_text("{1}, Sacrifice this artifact: Target opponent discards a card. If you control a Demon, that player loses 3 life."),
    )
}
