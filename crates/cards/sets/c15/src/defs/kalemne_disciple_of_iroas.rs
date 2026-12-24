use crate::ids::KALEMNE_DISCIPLE_OF_IROAS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kalemne, Disciple of Iroas: Double strike, vigilance
// Whenever you cast a creature spell with mana value 5 or greater, you get an experience counter.
// Kalemne gets +1/+1 for each experience counter you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KALEMNE_DISCIPLE_OF_IROAS, "Kalemne, Disciple of Iroas", "{2}{R}{W}", &["Giant", "Soldier"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .min_mana_value(5),
                ),
                vec![],
                Effect::experience(PlayerRef::Controller, 1),
            )
            .with_text("Whenever you cast a creature spell with mana value 5 or greater, you get an experience counter."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::experience(PlayerRef::Controller),
            toughness: Amount::experience(PlayerRef::Controller),
        }))
}
