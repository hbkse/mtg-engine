use crate::ids::GANDALF_FRIEND_OF_THE_SHIRE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gandalf, Friend of the Shire: Flash
// You may cast sorcery spells as though they had flash.
// Whenever the Ring tempts you, if you chose a creature other than Gandalf as your Ring-bearer, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_FRIEND_OF_THE_SHIRE,
        "Gandalf, Friend of the Shire",
        "{3}{U}",
        &["Avatar", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().with_type(CardType::Sorcery),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_choose_ring_bearer(ObjectFilter::creature().other()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever the Ring tempts you, if you chose a creature other than Gandalf as your Ring-bearer, draw a card."),
    )
}
