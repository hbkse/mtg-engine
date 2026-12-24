use crate::helpers::*;
use crate::ids::HEMLOCK_VIAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hemlock Vial: When this artifact enters, you draw a card and you lose 1 life.
// {B}, {T}, Sacrifice this artifact: Each equipped creature and Equipment you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEMLOCK_VIAL, "Hemlock Vial", "{1}{B}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(1),
                lose(1, PlayerRef::Controller),
            ]))
            .with_text("When this artifact enters, you draw a card and you lose 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                // Rule 611.2c: the set is fixed as it resolves.
                Effect::gain_keyword(
                    Objects::Matching(ObjectFilter::permanent().you_control().any_of(vec![
                        ObjectFilter::creature().equipped(true),
                        ObjectFilter::permanent().subtype("Equipment"),
                    ])),
                    Keyword::Deathtouch,
                ),
            )
            .with_text("{B}, {T}, Sacrifice this artifact: Each equipped creature and Equipment you control gains deathtouch until end of turn."),
        )
}
