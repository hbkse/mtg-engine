use crate::helpers::*;
use crate::ids::SWASHBUCKLER_EXTRAORDINAIRE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Swashbuckler Extraordinaire: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Whenever you attack, you may sacrifice one or more Treasures. When you do, up to that many target creatures gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWASHBUCKLER_EXTRAORDINAIRE, "Swashbuckler Extraordinaire", "{2}{R}", &["Dragon", "Rogue", "Warrior"], 2, 2)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("clb", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                // "You may sacrifice one or more": none is the choice not to.
                Effect::choose_any_number(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().subtype("Treasure").you_control(),
                )
                .named("chosen"),
                Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                // Rule 603.12.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("sacrificed"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().up_to(Amount::named("sacrificed"))],
                        effect: Box::new(Effect::gain_keyword(
                            Objects::EachTarget,
                            Keyword::DoubleStrike,
                        )),
                    },
                ),
            ]),
        )
        .with_text("Whenever you attack, you may sacrifice one or more Treasures. When you do, up to that many target creatures gain double strike until end of turn."),
    )
}
