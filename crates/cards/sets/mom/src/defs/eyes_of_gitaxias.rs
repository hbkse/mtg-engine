use crate::ids::EYES_OF_GITAXIAS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Eyes of Gitaxias: Incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EYES_OF_GITAXIAS, "Eyes of Gitaxias", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::incubate(Amount::Fixed(3)), Effect::draw(1)]),
    )
}
