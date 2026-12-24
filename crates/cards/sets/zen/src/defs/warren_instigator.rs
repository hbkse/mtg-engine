use crate::ids::WARREN_INSTIGATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warren Instigator: Double strike
// Whenever this creature deals damage to an opponent, you may put a Goblin creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARREN_INSTIGATOR, "Warren Instigator", "{R}{R}", &["Goblin", "Berserker"], 1, 1)
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
                    DamageRecipient::Player(Who::Opponent),
                ),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Creature)
                        .subtype("Goblin"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Whenever this creature deals damage to an opponent, you may put a Goblin creature card from your hand onto the battlefield."),
        )
}
