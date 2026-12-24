use crate::ids::VICTORYS_HERALD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Victory's Herald: Flying
// Whenever this creature attacks, attacking creatures gain flying and lifelink until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the attacking creatures as the ability resolves.
    let attackers = || Objects::Matching(ObjectFilter::creature().attacking());
    CardDefinition::creature(
        VICTORYS_HERALD,
        "Victory's Herald",
        "{3}{W}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(attackers(), Keyword::Flying),
                Effect::gain_keyword(attackers(), Keyword::Lifelink),
            ]),
        )
        .with_text("Whenever this creature attacks, attacking creatures gain flying and lifelink until end of turn."),
    )
}
